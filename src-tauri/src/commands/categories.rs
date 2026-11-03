//! Команды категорий: словари для чипов каталога и селектов добавления.

use tauri::State;

use super::run_blocking;
use crate::error::AppError;
use crate::services::db::model::CategoryDto;
use crate::services::db::{read, write};
use crate::state::AppState;

/// Все категории каталога (теги источника + пользовательские).
#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> Result<Vec<CategoryDto>, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(read::categories)).await
}

/// Создать пользовательскую категорию: существующий слаг вернётся как есть.
#[tauri::command]
pub async fn create_category(
    state: State<'_, AppState>,
    title: String,
) -> Result<CategoryDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::create_category(conn, &title))).await
}
