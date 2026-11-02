//! Команды каталога: выдача, карточка, похожие, счётчик копирований, добавление.

use tauri::State;

use super::run_blocking;
use crate::error::AppError;
use crate::services::db::model::{AddArtInput, ArtDto, SearchPageDto, SearchParamsDto};
use crate::services::db::{read, write};
use crate::state::AppState;

/// Страница выдачи с фильтрами: поиск, категория, сортировка, NSFW-гейт.
#[tauri::command]
pub async fn search_arts(
    state: State<'_, AppState>,
    params: SearchParamsDto,
) -> Result<SearchPageDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| read::search(conn, &params))).await
}

/// Полная карточка работы по id.
#[tauri::command]
pub async fn get_art(state: State<'_, AppState>, id: i64) -> Result<ArtDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || {
        catalog.with_conn(|conn| {
            read::get(conn, id)?.ok_or_else(|| AppError::NotFound(format!("арт {id} не найден")))
        })
    })
    .await
}

/// Похожие работы: пересечение категорий источника.
#[tauri::command]
pub async fn list_similar(
    state: State<'_, AppState>,
    id: i64,
    limit: Option<i64>,
) -> Result<Vec<ArtDto>, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| read::similar(conn, id, limit.unwrap_or(4))))
        .await
}

/// Инкремент счётчика копирований после успешной записи в буфер обмена.
#[tauri::command]
pub async fn report_copy(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::increment_copies(conn, id))).await
}

/// Добавить пользовательскую работу в локальную коллекцию.
#[tauri::command]
pub async fn add_art(state: State<'_, AppState>, input: AddArtInput) -> Result<i64, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::add_art(conn, &input))).await
}
