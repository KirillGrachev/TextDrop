//! Команды сидирования: статус для оверлея и запуск/повтор наполнения.

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Manager, State};

use super::run_blocking;
use crate::error::AppError;
use crate::services::db::model::{SeedStatusDto, SeedSummaryDto};
use crate::services::db::read;
use crate::services::seed;
use crate::state::AppState;

/// Фон первого запуска и команда повторной попытки используют один код:
/// флаг `seed_running` не даст стартовать двум прогонам одновременно.
pub async fn run_seed_background(handle: AppHandle) -> Result<SeedSummaryDto, AppError> {
    let state = handle.state::<AppState>();
    if state.seed_running.swap(true, Ordering::SeqCst) {
        return Err(AppError::Validation("сидирование уже выполняется".into()));
    }
    *state
        .last_seed_error
        .lock()
        .map_err(|_| AppError::Internal("блокировка статуса сида отравлена".into()))? = None;

    let catalog = state.catalog.clone();
    let result = seed::seed_once(catalog, Some(handle.clone())).await;

    handle
        .state::<AppState>()
        .seed_running
        .store(false, Ordering::SeqCst);
    match result {
        Ok(summary) => {
            tracing::info!(
                "сидирование завершено: добавлено {}, обновлено {}",
                summary.inserted,
                summary.updated
            );
            Ok(summary)
        }
        Err(error) => {
            let message = error.to_string();
            tracing::error!("сидирование не удалось: {message}");
            if let Ok(mut slot) = handle.state::<AppState>().last_seed_error.lock() {
                *slot = Some(message);
            }
            Err(error)
        }
    }
}

/// Состояние сидирования для UI: оверлей первого запуска и баннер ошибки.
#[tauri::command]
pub async fn seed_status(state: State<'_, AppState>) -> Result<SeedStatusDto, AppError> {
    let running = state.seed_running.load(Ordering::SeqCst);
    let last_error = state
        .last_seed_error
        .lock()
        .map_err(|_| AppError::Internal("блокировка статуса сида отравлена".into()))?
        .clone();
    let catalog = state.catalog.clone();
    let (seeded, seeded_at) = run_blocking(move || catalog.with_conn(read::seed_stats)).await?;

    let state_name = if running {
        "running"
    } else if last_error.is_some() {
        "error"
    } else if seeded == 0 {
        "empty"
    } else {
        "done"
    };
    Ok(SeedStatusDto {
        state: state_name.to_string(),
        total: seeded,
        seeded,
        last_error,
        seeded_at,
    })
}

/// Повторная попытка наполнения (кнопка «Повторить» в оверлее и каталоге).
#[tauri::command]
pub async fn seed_run(app: AppHandle) -> Result<SeedSummaryDto, AppError> {
    run_seed_background(app).await
}
