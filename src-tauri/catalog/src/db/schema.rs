//! Database schema and sequential migrations.
//!
//! Migrations run strictly in ascending version order inside one transaction:
//! half an applied schema is worse than none. A new migration is added as an
//! `if version < N { ... }` step plus a row in `schema_version`.

use rusqlite::Connection;

use crate::error::AppError;

/// Current schema version. A database newer than this is refused, so an older
/// build cannot silently misread a layout it does not understand.
pub const CURRENT_VERSION: i64 = 1;

/// Applied schema version, or 0 when `schema_version` does not exist yet.
pub fn current_version(conn: &Connection) -> Result<i64, AppError> {
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Db(format!("schema_version probe: {e}")))?;
    if !exists {
        return Ok(0);
    }
    let version: Option<i64> = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .map_err(|e| AppError::Db(format!("read schema version: {e}")))?;
    Ok(version.unwrap_or(0))
}

/// Apply every migration up to [`CURRENT_VERSION`] in one transaction.
pub fn migrate(conn: &Connection) -> Result<(), AppError> {
    let version = current_version(conn)?;
    if version > CURRENT_VERSION {
        return Err(AppError::Db(format!(
            "database was created by a newer build (schema v{version} > v{CURRENT_VERSION})"
        )));
    }
    if version == CURRENT_VERSION {
        return Ok(());
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("cannot start migration transaction: {e}")))?;

    if version < 1 {
        tx.execute_batch(SCHEMA_V1)
            .map_err(|e| AppError::Db(format!("migration v1: {e}")))?;
        tx.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (1, ?1)",
            [now_seconds()],
        )
        .map_err(|e| AppError::Db(format!("record schema v1: {e}")))?;
    }

    tx.commit()
        .map_err(|e| AppError::Db(format!("commit migration: {e}")))?;
    tracing::info!("database schema is now v{CURRENT_VERSION}");
    Ok(())
}

/// Cheap structural check run before a migration touches an existing file.
///
/// `quick_check` skips the expensive index/content cross-verification of
/// `integrity_check` but still catches a corrupt page chain. Migrating a
/// corrupt database is how a recoverable file becomes an unrecoverable one.
pub fn quick_check(conn: &Connection) -> Result<(), AppError> {
    let report: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|e| AppError::Db(format!("quick_check: {e}")))?;
    if report != "ok" {
        return Err(AppError::Db(format!(
            "database failed quick_check before migration: {report}"
        )));
    }
    Ok(())
}

/// v1: catalog of works, source and custom categories, links, indexes.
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

/// Current Unix time in seconds, used for `applied_at` / `added_at`.
///
/// A clock before the epoch (or a broken RTC) yields 0 rather than a panic:
/// a wrong timestamp must not stop the application from starting.
pub fn now_seconds() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH) {
        Ok(delta) => delta.as_secs() as i64,
        Err(error) => {
            tracing::warn!("system clock is before the Unix epoch: {error}");
            0
        }
    }
}
