//! DTO слоя базы: формы, которые уходят в IPC без преобразований.
//!
//! `rename_all = "camelCase"` зеркалится в `src/api/contracts.ts` фронтенда:
//! это единственные две точки, где контракт существует, правки синхронны.

use serde::{Deserialize, Serialize};

/** Категория каталога: тег источника (type/region) или пользовательская (custom). */
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: i64,
    pub slug: String,
    pub title: String,
    /** Природа категории: тип арта, регион-тег источника, пользовательская. */
    pub kind: String,
    pub sort: i64,
}

/** Работа каталога в полной форме: контент для `<pre>` и категории-чипы. */
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArtDto {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author: Option<String>,
    pub copies: i64,
    pub nsfw: bool,
    pub created_at: Option<i64>,
    pub added_at: i64,
    pub categories: Vec<CategoryDto>,
}

/** Параметры выдачи каталога (контракт команды `search_arts`). */
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchParamsDto {
    pub query: Option<String>,
    pub category_id: Option<i64>,
    /** Сортировка: `popular` (по копированиям) или `new` (по дате добавления). */
    pub sort: Option<String>,
    /** Показывать NSFW-работы: без флага выдача строго безопасная. */
    pub include_nsfw: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/** Страница выдачи: работы + точное общее число совпадений. */
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPageDto {
    pub items: Vec<ArtDto>,
    pub total: i64,
}

/** Запрос добавления пользовательской работы. */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddArtInput {
    pub title: String,
    pub content: String,
    pub category_ids: Vec<i64>,
    pub nsfw: bool,
}

/** Итог сидирования: сколько добавлено и пропущено как уже существующие. */
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedSummaryDto {
    pub inserted: i64,
    pub skipped: i64,
    pub total: i64,
}

/** Состояние сидирования для UI (оверлей первого запуска и повторные попытки). */
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedStatusDto {
    /** `empty` | `running` | `done` | `error`. */
    pub state: String,
    pub total: i64,
    pub seeded: i64,
    pub last_error: Option<String>,
    pub seeded_at: Option<i64>,
}

/** Live-событие канала `seed` (serde tag = "state"). */
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedEventDto {
    pub state: String,
    pub fetched: Option<i64>,
    pub total: Option<i64>,
    pub message: Option<String>,
}
