//! Схема базы и последовательные миграции.
//!
//! Миграции применяются строго по возрастающей версии внутри одной транзакции:
//! половина применившейся схемы хуже отсутствующей. Новая миграция добавляется
//! шагом `if version < N { ... }` и записью в `schema_version`.

use rusqlite::Connection;

use crate::error::AppError;

/// Текущая версия схемы: новее её приложение не открывает базу (защита от даунгрейда).
pub const CURRENT_VERSION: i64 = 1;

/// Версия применённой схемы: 0, если таблица `schema_version` ещё не создана.
pub fn current_version(conn: &Connection) -> Result<i64, AppError> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Db(format!("проверка schema_version: {e}")))?;
    if !exists {
        return Ok(0);
    }
    let version: Option<i64> = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .map_err(|e| AppError::Db(format!("чтение версии схемы: {e}")))?;
    Ok(version.unwrap_or(0))
}

/// Применить все миграции до [`CURRENT_VERSION`] одной транзакцией.
pub fn migrate(conn: &Connection) -> Result<(), AppError> {
    let version = current_version(conn)?;
    if version > CURRENT_VERSION {
        return Err(AppError::Db(format!(
            "база создана более новой версией приложения (schema v{version} > v{CURRENT_VERSION})"
        )));
    }
    if version == CURRENT_VERSION {
        return Ok(());
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("не удалось начать транзакцию миграции: {e}")))?;

    if version < 1 {
        tx.execute_batch(SCHEMA_V1)
            .map_err(|e| AppError::Db(format!("миграция v1: {e}")))?;
        tx.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (1, ?1)",
            [now_seconds()],
        )
        .map_err(|e| AppError::Db(format!("запись версии схемы v1: {e}")))?;
    }

    tx.commit()
        .map_err(|e| AppError::Db(format!("коммит миграции: {e}")))?;
    tracing::info!("схема базы доведена до v{CURRENT_VERSION}");
    Ok(())
}

/// v1: каталог работ, категории источника и пользовательские, связи, индексы.
const SCHEMA_V1: &str = "
CREATE TABLE schema_version (
    version    INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE categories (
    id    INTEGER PRIMARY KEY,
    slug  TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    kind  TEXT NOT NULL CHECK (kind IN ('type', 'region', 'custom')),
    sort  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE arts (
    id         INTEGER PRIMARY KEY,
    source     TEXT UNIQUE,
    title      TEXT NOT NULL,
    content    TEXT NOT NULL,
    author     TEXT,
    copies     INTEGER NOT NULL DEFAULT 0,
    nsfw       INTEGER NOT NULL DEFAULT 0,
    origin     TEXT NOT NULL DEFAULT 'seed' CHECK (origin IN ('seed', 'local')),
    created_at INTEGER,
    added_at   INTEGER NOT NULL
);

CREATE TABLE art_categories (
    art_id      INTEGER NOT NULL REFERENCES arts(id) ON DELETE CASCADE,
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    PRIMARY KEY (art_id, category_id)
);

CREATE INDEX idx_arts_title ON arts(title);
CREATE INDEX idx_arts_added ON arts(added_at DESC);
CREATE INDEX idx_art_categories_category ON art_categories(category_id);
";

/// Текущее unix-время в секундах: метки applied_at/added_at.
pub fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
