//! System commands: IPC diagnostics and window lifecycle.

use std::sync::atomic::Ordering;

use tauri::State;
use textdrop_catalog::error::AppError;

use crate::state::AppState;

/// IPC liveness probe (used by contract tests and dev logs).
#[tauri::command]
pub async fn ping() -> String {
    "pong".to_string()
}

/// Binary version: needed by the About screen and incident logs.
#[tauri::command]
pub async fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Show the main window once the frontend splash is done.
///
/// The window starts hidden (`visible: false` in tauri.conf.json) so the user
/// never sees an empty WebView frame: the frontend calls this command when the
/// splash is painted and the store is hydrated.
#[tauri::command]
pub async fn show_main_window(
    state: State<'_, AppState>,
    window: tauri::Window,
) -> Result<(), AppError> {
    // Tells the reveal fallback that the interface is alive.
    state.window_shown().store(true, Ordering::Release);
    window
        .show()
        .map_err(|e| AppError::Internal(format!("cannot show window: {e}")))?;
    window
        .set_focus()
        .map_err(|e| AppError::Internal(format!("cannot focus window: {e}")))?;
    Ok(())
}

/// Directory holding the daily log files, for the About screen.
#[tauri::command]
pub async fn log_directory(app: tauri::AppHandle) -> Result<String, AppError> {
    use tauri::Manager;
    let dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("log directory is unavailable: {e}")))?;
    Ok(dir.to_string_lossy().to_string())
}
