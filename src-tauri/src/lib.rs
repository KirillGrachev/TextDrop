//! TextDrop — a local text-art catalog.
//!
//! The application crate owns only what is Tauri-specific: window lifecycle,
//! IPC commands and the event sink. The domain (SQLite catalog, migrations,
//! source client and parser) lives in the Tauri-free [`textdrop_catalog`]
//! crate, which is compiled and tested without a WebView toolchain.
//!
//! Layers:
//! - [`commands`] — thin Tauri IPC commands: validation and service calls only;
//! - [`state`] — shared state: the catalog handle and the seeding flags;
//! - [`textdrop_catalog`] — storage and seeding.

pub mod commands;
pub mod state;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::Manager;
use textdrop_catalog::db;

/// How long the shell may take to paint before Rust shows the window anyway.
///
/// The window starts hidden so the user never sees an empty WebView frame. If
/// the bundle fails to load, nothing calls `show_main_window` and the app
/// would stay invisible with no way to reach it: this is the way out.
const WINDOW_FALLBACK: Duration = Duration::from_secs(8);

/// Window setup: state with the catalog, then the first background seed.
///
/// A separate function keeps the explicit error type (`Box<dyn Error>`) that
/// the `setup` contract requires: inside a closure, inference trips over `?`.
fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("application data directory is unavailable: {e}"))?;
    app.manage(state::AppState::open(&data_dir).map_err(|e| e.to_string())?);

    // Fallback reveal: independent of the frontend, so a broken bundle still
    // produces a visible window and a log line instead of a silent nothing.
    let fallback_handle = app.handle().clone();
    let shown = app.state::<state::AppState>().window_shown();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(WINDOW_FALLBACK).await;
        if shown.load(Ordering::Acquire) {
            return;
        }
        tracing::warn!(
            "the interface did not report readiness in {}s; showing the window anyway",
            WINDOW_FALLBACK.as_secs()
        );
        if let Some(window) = fallback_handle.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
    });

    // First run: the catalog is empty, so fill it from the source in the
    // background while the UI shows an overlay driven by the `seed` channel.
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<state::AppState>();
        let seeded = match state.catalog.with_conn(db::read::seed_stats) {
            Ok((seeded, _)) => seeded,
            Err(error) => {
                tracing::error!("cannot read seed statistics: {error}");
                return;
            }
        };
        if seeded == 0 {
            tracing::info!("first run: seeding the starter catalog");
            if let Err(error) = commands::seed::run_seed_background(handle).await {
                tracing::error!("first seeding failed: {error}");
            }
        }
    });
    Ok(())
}

/// Initialize tracing, build the window, the state and the first seed.
///
/// The default log filter is `textdrop=debug,textdrop_catalog=debug,info`:
/// our own modules are verbose in debug builds, foreign crates only log at
/// info and above. `RUST_LOG` overrides it.
pub fn run() {
    let builder = tauri::Builder::default()
        // Registered first: a second launch must be handed to the running
        // instance before any window or database is created.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            logging::init(app.handle());
            setup_app(app)
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
            commands::system::app_version,
            commands::system::show_main_window,
            commands::system::log_directory,
            commands::categories::list_categories,
            commands::categories::create_category,
            commands::arts::search_arts,
            commands::arts::get_art,
            commands::arts::list_similar,
            commands::arts::report_copy,
            commands::arts::add_art,
            commands::arts::update_art,
            commands::arts::delete_art,
            commands::arts::set_favorite,
            commands::arts::find_duplicate,
            commands::data::export_catalog,
            commands::data::import_catalog,
            commands::seed::seed_status,
            commands::seed::seed_run,
        ])
        .run(tauri::generate_context!())
        .expect("TextDrop failed to start");
}

/// Where the log file lives, for the About screen and for bug reports.
pub mod logging {
    use std::panic;

    use tauri::{AppHandle, Manager};
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    use tracing_subscriber::EnvFilter;

    /// Install a daily rolling log file plus a panic hook that writes to it.
    ///
    /// The worker guard is leaked deliberately: it must outlive every logger
    /// call, including the ones made while the process is tearing down.
    pub fn init(app: &AppHandle) {
        let filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("textdrop=info,textdrop_catalog=info,warn"));

        let dir = app.path().app_log_dir().ok();
        if let Some(dir) = dir {
            if std::fs::create_dir_all(&dir).is_ok() {
                let appender = tracing_appender::rolling::daily(&dir, "textdrop.log");
                let (writer, guard) = tracing_appender::non_blocking(appender);
                std::mem::forget(guard);
                let file_layer = tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .with_writer(writer);
                let _ = tracing_subscriber::registry()
                    .with(filter)
                    .with(file_layer)
                    .try_init();
                tracing::info!("log directory: {}", dir.display());
                install_panic_hook();
                return;
            }
        }

        // No writable log directory: keep console logging so a developer
        // running from a terminal still sees everything.
        let _ = tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer())
            .try_init();
        install_panic_hook();
    }

    /// Record a panic before the process dies. The release profile aborts on
    /// panic, so without this hook the window would simply vanish.
    fn install_panic_hook() {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let location = info
                .location()
                .map(|place| format!("{}:{}", place.file(), place.line()))
                .unwrap_or_else(|| "unknown location".to_string());
            tracing::error!("panic at {location}: {info}");
            previous(info);
        }));
    }
}
