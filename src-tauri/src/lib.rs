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

use tauri::Manager;
use textdrop_catalog::db;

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
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new("textdrop=debug,textdrop_catalog=debug,info")
            }),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(setup_app)
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
            commands::system::app_version,
            commands::system::show_main_window,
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
