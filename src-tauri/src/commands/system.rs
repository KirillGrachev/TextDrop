//! System commands: IPC diagnostics and window lifecycle.

use textdrop_catalog::error::AppError;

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
pub async fn show_main_window(window: tauri::Window) -> Result<(), AppError> {
    window
        .show()
        .map_err(|e| AppError::Internal(format!("cannot show window: {e}")))?;
    window
        .set_focus()
        .map_err(|e| AppError::Internal(format!("cannot focus window: {e}")))?;
    Ok(())
}
