//! Category commands: dictionaries for catalog chips and the Add selects.

use tauri::State;
use textdrop_catalog::db::model::CategoryDto;
use textdrop_catalog::db::{read, write};
use textdrop_catalog::error::AppError;

use super::run_blocking;
use crate::state::AppState;

/// Every catalog category (source tags plus user ones).
#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> Result<Vec<CategoryDto>, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(read::categories)).await
}

/// Create a user category. An existing slug is returned unchanged.
#[tauri::command]
pub async fn create_category(
    state: State<'_, AppState>,
    title: String,
) -> Result<CategoryDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::create_category(conn, &title))).await
}
