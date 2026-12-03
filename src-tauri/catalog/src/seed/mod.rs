//! Seeding orchestrator: network -> parse -> one transaction.
//!
//! Seeding is idempotent (upsert by `source`) and never touches user work, so
//! repeat runs are safe: they refresh existing rows and add new post ids.
//!
//! The orchestrator is Tauri-free. Progress is reported through a
//! [`ProgressSink`]; the application crate implements it with `AppHandle::emit`
//! on the `seed` channel, and tests use a recording sink.

pub mod model;
pub mod source;
pub mod valorant;

use std::collections::HashMap;

use model::{SeedEventDto, SeedEventState, SeedSummaryDto};

use crate::db::{write, Catalog};
use crate::error::AppError;

pub use model::{SeedArt, SeedState, SeedStatusDto, SeedTag};

/// Where seeding progress is reported.
///
/// Implementations must be cheap and non-blocking: `emit` is called from the
/// seeding task, and a slow sink would stall the run.
pub trait ProgressSink: Send + Sync {
    fn emit(&self, event: SeedEventDto);
}

/// Sink that discards progress: tests and headless runs.
pub struct NoopSink;

impl ProgressSink for NoopSink {
    fn emit(&self, _event: SeedEventDto) {}
}

/// A full seeding run: tag dictionary, browse page, parse, write.
///
/// Must be polled inside a tokio runtime — the storage step is moved to the
/// blocking pool so the transaction never occupies an async worker. Tauri's
/// async runtime is tokio, so the application satisfies this by construction.
pub async fn seed_once(
    catalog: Catalog,
    sink: &dyn ProgressSink,
) -> Result<SeedSummaryDto, AppError> {
    sink.emit(SeedEventDto::phase(SeedEventState::Started));
    match run(catalog, sink).await {
        Ok(summary) => {
            sink.emit(SeedEventDto {
                state: SeedEventState::Finished,
                fetched: Some(summary.inserted),
                total: Some(summary.total),
                message: None,
            });
            Ok(summary)
        }
        Err(error) => {
            sink.emit(SeedEventDto {
                state: SeedEventState::Error,
                fetched: None,
                total: None,
                message: Some(error.to_string()),
            });
            Err(error)
        }
    }
}

async fn run(catalog: Catalog, sink: &dyn ProgressSink) -> Result<SeedSummaryDto, AppError> {
    let tags = source::fetch_tags().await?;
    let html = source::fetch_browse().await?;
    let names: HashMap<i64, String> = tags.into_iter().map(|tag| (tag.id, tag.name)).collect();
    let arts = valorant::parse_browse(&html, &names)?;
    let fetched = arts.len() as i64;
    sink.emit(SeedEventDto {
        state: SeedEventState::Progress,
        fetched: Some(fetched),
        total: Some(fetched),
        message: None,
    });

    let (inserted, updated) = tokio::task::spawn_blocking(move || {
        catalog.with_conn(|conn| write::upsert_seed(conn, &arts))
    })
    .await
    .map_err(|e| AppError::Internal(format!("seed storage task failed: {e}")))??;

    Ok(SeedSummaryDto {
        inserted,
        updated,
        total: fetched,
    })
}
