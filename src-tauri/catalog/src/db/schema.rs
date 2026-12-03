//! Database schema and sequential migrations.
//!
//! Migrations run strictly in ascending version order inside one transaction:
//! half an applied schema is worse than none. A new migration is added as an
//! `if version < N { ... }` step plus a row in `schema_version`.

use rusqlite::Connection;

use crate::error::AppError;

/// Current schema version. A database newer than this is refused, so an older
/// build cannot silently misread a layout it does not understand.
pub const CURRENT_VERSION: i64 = 2;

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

    if version < 2 {
        tx.execute_batch(SCHEMA_V2)
            .map_err(|e| AppError::Db(format!("migration v2: {e}")))?;
        tx.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (2, ?1)",
            [now_seconds()],
        )
        .map_err(|e| AppError::Db(format!("record schema v2: {e}")))?;
    }

    tx.commit()
        .map_err(|e| AppError::Db(format!("commit migration: {e}")))?;

    if version < 2 {
        backfill_v2(conn)?;
    }
    tracing::info!("database schema is now v{CURRENT_VERSION}");
    Ok(())
}

/// Fill the v2 columns for rows written by an older build.
///
/// Two things cannot be expressed in SQL and are done here:
/// - the case-folded keys need Unicode lowering (`model::text_key`), which
///   SQLite's `lower()` does not do beyond ASCII;
/// - the copy counter of a seeded row was, until v2, the number published by
///   the source with local increments mixed in. It moves to `source_copies`
///   so the next seed refresh cannot destroy it, and `copies` starts from 0
///   as the honest count of copies made in this installation.
fn backfill_v2(conn: &Connection) -> Result<(), AppError> {
    let rows: Vec<(i64, String, Option<String>, String, String, i64)> = {
        let mut stmt = conn
            .prepare("SELECT id, title, author, content, origin, copies FROM arts")
            .map_err(|e| AppError::Db(format!("prepare v2 backfill: {e}")))?;
        let mapped = stmt
            .query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            })
            .map_err(|e| AppError::Db(format!("query v2 backfill: {e}")))?;
        mapped
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Db(format!("read v2 backfill: {e}")))?
    };

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("v2 backfill transaction: {e}")))?;
    {
        let mut update = tx
            .prepare(
                "UPDATE arts
                    SET search_text = ?1, title_key = ?2, author_key = ?3,
                        source_copies = ?4, copies = ?5
                  WHERE id = ?6",
            )
            .map_err(|e| AppError::Db(format!("prepare v2 update: {e}")))?;
        for (id, title, author, content, origin, copies) in rows {
            let author = author.unwrap_or_default();
            let seeded = origin == "seed";
            update
                .execute(rusqlite::params![
                    super::model::text_key(&format!("{title}\n{author}\n{content}")),
                    super::model::text_key(&title),
                    super::model::text_key(&author),
                    if seeded { copies } else { 0 },
                    if seeded { 0 } else { copies },
                    id,
                ])
                .map_err(|e| AppError::Db(format!("v2 backfill art {id}: {e}")))?;
        }
    }
    tx.commit()
        .map_err(|e| AppError::Db(format!("commit v2 backfill: {e}")))?;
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

/// The v1 script, exposed to the migration test that builds an old file.
#[doc(hidden)]
pub const SCHEMA_V1_FOR_TESTS: &str = SCHEMA_V1;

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

/// v2: local counters kept apart from the source, favourites, and case-folded
/// search keys. The keys are written by Rust (`model::text_key`), not by SQL:
/// SQLite `lower()` is ASCII-only.
const SCHEMA_V2: &str = "
ALTER TABLE arts ADD COLUMN source_copies INTEGER NOT NULL DEFAULT 0;
ALTER TABLE arts ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE arts ADD COLUMN search_text TEXT NOT NULL DEFAULT '';
ALTER TABLE arts ADD COLUMN title_key TEXT NOT NULL DEFAULT '';
ALTER TABLE arts ADD COLUMN author_key TEXT NOT NULL DEFAULT '';

CREATE INDEX idx_arts_popular ON arts((copies + source_copies) DESC, added_at DESC, id DESC);
CREATE INDEX idx_arts_title_key ON arts(title_key, id);
CREATE INDEX idx_arts_author_key ON arts(author_key);
CREATE INDEX idx_arts_origin ON arts(origin, added_at DESC);
CREATE INDEX idx_arts_favorite ON arts(favorite, added_at DESC);
";
