//! Collection transfer: export to a file the user chose, import from one.
//!
//! The path comes from the platform save/open dialog (`tauri-plugin-dialog`),
//! never from a typed string in the interface. Reading is capped so a hostile
//! or accidentally chosen file cannot exhaust memory.

use std::path::PathBuf;

use tauri::State;
use textdrop_catalog::db::model::{CatalogExport, ImportSummaryDto};
use textdrop_catalog::db::write;
use textdrop_catalog::error::AppError;

use super::run_blocking;
use crate::state::AppState;

/// Upper bound on an import file: 32 MiB is far above a full catalog.
const MAX_IMPORT_BYTES: u64 = 32 * 1024 * 1024;

/// Write the whole collection as JSON to `path`.
#[tauri::command]
pub async fn export_catalog(state: State<'_, AppState>, path: String) -> Result<i64, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || {
        let export = catalog.with_conn(write::export_catalog)?;
        let json = serde_json::to_vec_pretty(&export)
            .map_err(|e| AppError::Internal(format!("cannot serialize the export: {e}")))?;
        let count = export.arts.len() as i64;
        std::fs::write(&path, json)
            .map_err(|e| AppError::Internal(format!("cannot write {path}: {e}")))?;
        tracing::info!("exported {count} works to {path}");
        Ok(count)
    })
    .await
}

/// Merge a previously exported collection from `path`.
#[tauri::command]
pub async fn import_catalog(
    state: State<'_, AppState>,
    path: String,
) -> Result<ImportSummaryDto, AppError> {
    let catalog = state.catalog.clone();
    run_blocking(move || {
        let file = PathBuf::from(&path);
        let size = std::fs::metadata(&file)
            .map_err(|e| AppError::Validation(format!("cannot read {path}: {e}")))?
            .len();
        if size > MAX_IMPORT_BYTES {
            return Err(AppError::Validation(format!(
                "file is {size} bytes, over the {MAX_IMPORT_BYTES}-byte import cap"
            )));
        }
        let bytes = std::fs::read(&file)
            .map_err(|e| AppError::Validation(format!("cannot read {path}: {e}")))?;
        let export: CatalogExport = serde_json::from_slice(&bytes)
            .map_err(|e| AppError::Validation(format!("not a TextDrop export: {e}")))?;
        let summary = catalog.with_conn(|conn| write::import_catalog(conn, &export))?;
        tracing::info!(
            "imported {} new and {} refreshed works from {path}",
            summary.arts_added,
            summary.arts_updated
        );
        Ok(summary)
    })
    .await
}
