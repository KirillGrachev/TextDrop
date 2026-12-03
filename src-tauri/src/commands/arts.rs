//! Catalog commands: page, card, similar work, copy counter, adding work.

use tauri::State;
use textdrop_catalog::db::model::{
    AddArtInput, ArtDto, SearchPageDto, SearchParamsDto, UpdateArtInput,
};
use textdrop_catalog::db::{read, write};
use textdrop_catalog::error::AppError;

use super::run_blocking;
use crate::state::AppState;

/// Default size of the "similar" rail when the caller does not specify one.
const DEFAULT_SIMILAR_LIMIT: i64 = 4;

/// A page of results with filters: search, category, ordering, NSFW gate.
#[tauri::command]
pub async fn search_arts(
    state: State<'_, AppState>,
    params: SearchParamsDto,
) -> Result<SearchPageDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| read::search(conn, &params))).await
}

/// Full card of one work by id.
#[tauri::command]
pub async fn get_art(state: State<'_, AppState>, id: i64) -> Result<ArtDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || {
        catalog.with_conn(|conn| {
            read::get(conn, id)?.ok_or_else(|| AppError::NotFound(format!("art {id} not found")))
        })
    })
    .await
}

/// Similar work: shared source categories.
#[tauri::command]
pub async fn list_similar(
    state: State<'_, AppState>,
    id: i64,
    limit: Option<i64>,
) -> Result<Vec<ArtDto>, AppError> {
    let catalog = state.catalog.clone();
    let limit = limit.unwrap_or(DEFAULT_SIMILAR_LIMIT);
    run_blocking(move || catalog.with_conn(|conn| read::similar(conn, id, limit))).await
}

/// Increment the copy counter after a successful clipboard write.
#[tauri::command]
pub async fn report_copy(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::increment_copies(conn, id))).await
}

/// Add a user work to the local collection.
#[tauri::command]
pub async fn add_art(state: State<'_, AppState>, input: AddArtInput) -> Result<i64, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::add_art(conn, &input))).await
}

/// Edit a work the user added. Seeded work is refused by the storage layer.
#[tauri::command]
pub async fn update_art(
    state: State<'_, AppState>,
    id: i64,
    input: UpdateArtInput,
) -> Result<(), AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::update_art(conn, id, &input))).await
}

/// Delete a work the user added, with its category links.
#[tauri::command]
pub async fn delete_art(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::delete_art(conn, id))).await
}

/// Mark or unmark a favourite. Local state: a refresh never clears it.
#[tauri::command]
pub async fn set_favorite(
    state: State<'_, AppState>,
    id: i64,
    favorite: bool,
) -> Result<(), AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::set_favorite(conn, id, favorite))).await
}

/// Id of an existing work with the same text, if any: the Add screen warns
/// before storing a second copy of a paste.
#[tauri::command]
pub async fn find_duplicate(
    state: State<'_, AppState>,
    content: String,
) -> Result<Option<i64>, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || catalog.with_conn(|conn| write::find_duplicate(conn, &content))).await
}
