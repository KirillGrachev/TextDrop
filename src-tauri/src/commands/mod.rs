//! Tauri IPC commands: the thin layer between the UI and the domain.
//!
//! Layer rule: a command holds no application logic — only input validation,
//! a service call and mapping failures to [`textdrop_catalog::error::AppError`].
//! Blocking work (SQLite) never runs on the window thread.

pub mod arts;
pub mod categories;
pub mod data;
pub mod seed;
pub mod system;

use textdrop_catalog::error::AppError;

/// Run blocking work off the window thread.
///
/// In Tauri v2 **synchronous** commands execute on the window's main thread
/// (the window/WebView event loop). Waiting for the database mutex inside such
/// a command freezes the whole window: no typing, no title-bar dragging.
/// Every command that touches SQLite is therefore wrapped in `spawn_blocking`:
/// the main thread only awaits a finished result.
pub(crate) async fn run_blocking<F, T>(job: F) -> Result<T, AppError>
where
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))?
}
