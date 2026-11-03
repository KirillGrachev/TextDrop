//! Оркестратор стартового наполнения: сеть -> разбор -> транзакция в базу.
//!
//! Сид идемпотентен (upsert по `source`) и не трогает пользовательские работы,
//! поэтому повторные прогоны безопасны: докидываются только новые post_id.

pub mod client;
pub mod valorant;

use std::collections::HashMap;

use tauri::{AppHandle, Emitter};

use crate::error::AppError;
use crate::services::db::model::{SeedEventDto, SeedSummaryDto};
use crate::services::db::{write, Catalog};

/** Тег источника в форме категории: имя и природа (type/region). */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedTag {
    pub title: String,
    pub kind: String,
}

/** Разобранная карточка источника до записи в базу. */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedArt {
    pub post_id: i64,
    pub title: String,
    pub content: String,
    pub author: Option<String>,
    pub copies: i64,
    pub created_at: Option<i64>,
    pub tags: Vec<SeedTag>,
    pub nsfw: bool,
}

/// Полный прогон сидирования: словарь тегов, страница выдачи, разбор, запись.
/// События канала `seed` уходят в UI, если передан `AppHandle`.
pub async fn seed_once(
    catalog: Catalog,
    app: Option<AppHandle>,
) -> Result<SeedSummaryDto, AppError> {
    emit(&app, "started", None, None, None);
    match seed_inner(catalog, &app).await {
        Ok(summary) => {
            emit(
                &app,
                "finished",
                Some(summary.inserted),
                Some(summary.total),
                None,
            );
            Ok(summary)
        }
        Err(error) => {
            emit(&app, "error", None, None, Some(error.to_string()));
            Err(error)
        }
    }
}

/// Сеть -> разбор -> транзакция: явная сигнатура фиксирует тип ошибки,
/// который в анонимном async-блоке не выводится из ветки обработки ошибки.
async fn seed_inner(catalog: Catalog, app: &Option<AppHandle>) -> Result<SeedSummaryDto, AppError> {
    let tags = client::fetch_tags().await?;
    let html = client::fetch_browse().await?;
    let names: HashMap<i64, String> = tags
        .into_iter()
        .map(|(id, name, _count)| (id, name))
        .collect();
    let arts = valorant::parse_browse(&html, &names)?;
    let fetched = arts.len() as i64;
    emit(app, "progress", Some(fetched), Some(fetched), None);

    let catalog = catalog.clone();
    let (inserted, updated) = tauri::async_runtime::spawn_blocking(move || {
        catalog.with_conn(|conn| write::upsert_seed(conn, &arts))
    })
    .await
    .map_err(|e| AppError::Internal(format!("задача записи сида аварировала: {e}")))??;

    Ok(SeedSummaryDto {
        inserted,
        updated,
        total: fetched,
    })
}

/// Событие канала `seed`: фронтенд держит по нему оверлей первого запуска.
fn emit(
    app: &Option<AppHandle>,
    state: &str,
    fetched: Option<i64>,
    total: Option<i64>,
    message: Option<String>,
) {
    let Some(app) = app else { return };
    if let Err(error) = app.emit(
        "seed",
        SeedEventDto {
            state: state.to_string(),
            fetched,
            total,
            message,
        },
    ) {
        tracing::warn!("не удалось послать событие seed/{state}: {error}");
    }
}
