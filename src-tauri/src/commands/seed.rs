//! Seeding commands: status for the overlay, and starting/retrying a run.

use tauri::{AppHandle, Emitter, Manager, State};
use textdrop_catalog::db::read;
use textdrop_catalog::error::AppError;
use textdrop_catalog::seed;
use textdrop_catalog::seed::model::{SeedEventDto, SeedState, SeedStatusDto, SeedSummaryDto};

use super::run_blocking;
use crate::state::AppState;

/// Forwards core seeding progress to the UI on the `seed` channel.
struct EventSink(AppHandle);

impl seed::ProgressSink for EventSink {
    fn emit(&self, event: SeedEventDto) {
        let phase = event.state;
        if let Err(error) = self.0.emit("seed", event) {
            tracing::warn!("cannot emit seed/{phase:?}: {error}");
        }
    }
}

/// The first-run background task and the retry command share this code path.
/// The seeding slot in [`AppState`] prevents two concurrent runs, and the guard
/// releases the slot even if the run panics or is cancelled.
pub async fn run_seed_background(handle: AppHandle) -> Result<SeedSummaryDto, AppError> {
    let state = handle.state::<AppState>();
    let Some(guard) = state.try_begin_seed() else {
        return Err(AppError::Validation("seeding is already running".into()));
    };
    state.set_last_seed_error(None);

    let catalog = state.catalog.clone();
    let sink = EventSink(handle.clone());
    let result = seed::seed_once(catalog, &sink).await;
    drop(guard);

    let state = handle.state::<AppState>();
    match result {
        Ok(summary) => {
            tracing::info!(
                "seeding finished: {} added, {} refreshed",
                summary.inserted,
                summary.updated
            );
            Ok(summary)
        }
        Err(error) => {
            let message = error.to_string();
            tracing::error!("seeding failed: {message}");
            state.set_last_seed_error(Some(message));
            Err(error)
        }
    }
}

/// Seeding status for the UI: first-run overlay and error banner.
#[tauri::command]
pub async fn seed_status(state: State<'_, AppState>) -> Result<SeedStatusDto, AppError> {
    let running = state.seed_running();
    let last_error = state.last_seed_error();
    let catalog = state.catalog.clone();
    let (seeded, seeded_at) = run_blocking(move || catalog.with_conn(read::seed_stats)).await?;

    let phase = if running {
        SeedState::Running
    } else if last_error.is_some() {
        SeedState::Error
    } else if seeded == 0 {
        SeedState::Empty
    } else {
        SeedState::Done
    };
    Ok(SeedStatusDto {
        state: phase,
        total: seeded,
        seeded,
        last_error,
        seeded_at,
    })
}

/// Retry seeding (the "Retry" button in the overlay and the catalog).
#[tauri::command]
pub async fn seed_run(app: AppHandle) -> Result<SeedSummaryDto, AppError> {
    run_seed_background(app).await
}
