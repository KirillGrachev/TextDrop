//! Local catalog storage: SQLite with sequential migrations.
//!
//! Unlike PhoneBook's rebuildable cache, this database holds both seeded
//! content and the user's own work, so the schema is versioned through the
//! `schema_version` table and a consistent snapshot is taken before any
//! migration (see [`Catalog::open`]).
//!
//! Concurrency model: one connection behind a mutex. Every lock is held for
//! one query or one transaction; callers move long work off the window thread
//! (`commands::run_blocking` in the application crate). `busy_timeout` covers
//! the case where another process (a backup tool, a second instance) holds the
//! file: SQLite waits instead of failing the command with `SQLITE_BUSY`.

pub mod model;
pub mod read;
pub mod schema;
pub mod write;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rusqlite::Connection;

use crate::error::AppError;

/// How long SQLite waits for a competing writer before reporting `SQLITE_BUSY`.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Handle to the local catalog: cheap to clone (`Arc` inside).
#[derive(Clone)]
pub struct Catalog {
    conn: Arc<Mutex<Connection>>,
}

impl Catalog {
    /// Open (or create) the database in the application data directory and
    /// apply migrations.
    pub fn open(dir: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(dir)
            .map_err(|e| AppError::Db(format!("cannot create database directory: {e}")))?;
        let path = dir.join("textdrop.db");

        let conn = Connection::open(&path)
            .map_err(|e| AppError::Db(format!("cannot open database: {e}")))?;
        configure(&conn)?;

        // WAL: background seeding must not block reads coming from the UI.
        // `synchronous = NORMAL` is the documented WAL pairing: a committed
        // transaction survives an application crash, and only an OS-level
        // power loss can drop the last few commits. The catalog is not a
        // ledger, and the alternative (FULL) fsyncs every copy counter bump.
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| AppError::Db(format!("pragma journal_mode: {e}")))?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(|e| AppError::Db(format!("pragma synchronous: {e}")))?;

        let catalog = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Structural check on every open, not only before a migration: a
        // corrupt file at the current version used to surface as a random
        // query failure much later, with no hint that the file is the problem.
        let version = catalog.with_conn(schema::current_version)?;
        if version > 0 {
            catalog.with_conn(schema::quick_check)?;
        }
        if version > 0 && version < schema::CURRENT_VERSION {
            snapshot_before_migration(&catalog, dir, version)?;
        }

        catalog.with_conn(schema::migrate)?;
        Ok(catalog)
    }

    /// Open an in-memory catalog: the same schema and pragmas, no filesystem.
    ///
    /// Public because integration tests link this crate as an external
    /// dependency, where `cfg(test)` is not set.
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| AppError::Db(format!("cannot open in-memory database: {e}")))?;
        configure(&conn)?;
        let catalog = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        catalog.with_conn(schema::migrate)?;
        Ok(catalog)
    }

    /// Run work on the connection under a short lock.
    pub fn with_conn<F, T>(&self, job: F) -> Result<T, AppError>
    where
        F: FnOnce(&Connection) -> Result<T, AppError>,
    {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("database mutex is poisoned".to_string()))?;
        job(&conn)
    }
}

/// Pragmas every connection needs, in-memory ones included.
fn configure(conn: &Connection) -> Result<(), AppError> {
    // Foreign keys are off by default in SQLite: without this pragma the
    // ON DELETE CASCADE links on an art would silently do nothing.
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| AppError::Db(format!("pragma foreign_keys: {e}")))?;
    conn.busy_timeout(BUSY_TIMEOUT)
        .map_err(|e| AppError::Db(format!("busy_timeout: {e}")))?;
    Ok(())
}

/// Take a consistent pre-migration snapshot named after the schema version we
/// are leaving, so user work survives a bad migration or a version rollback.
///
/// `VACUUM INTO` is used instead of copying the file: in WAL mode the newest
/// committed pages live in `textdrop.db-wal`, so a plain `fs::copy` of the
/// `.db` file alone can capture a torn state. `VACUUM INTO` writes a
/// transactionally consistent, compacted copy through SQLite itself.
///
/// The name carries the *source* version, which makes the operation
/// idempotent: an existing `pre-v1` snapshot is already a valid image of that
/// schema and is never overwritten by a later, partially migrated state.
fn snapshot_before_migration(
    catalog: &Catalog,
    dir: &Path,
    from_version: i64,
) -> Result<(), AppError> {
    let backup: PathBuf = dir.join(format!("textdrop.db.pre-v{from_version}"));
    if backup.exists() {
        tracing::info!(
            "pre-migration snapshot already present, keeping it: {}",
            backup.display()
        );
        return Ok(());
    }
    catalog.with_conn(|conn| {
        // The path is a bound parameter, never interpolated SQL.
        conn.execute("VACUUM INTO ?1", [backup.to_string_lossy().as_ref()])
            .map_err(|e| AppError::Db(format!("cannot snapshot database before migration: {e}")))?;
        Ok(())
    })?;
    tracing::info!("pre-migration snapshot written: {}", backup.display());
    Ok(())
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use crate::db::model::AddArtInput;

    fn catalog_with_one_art(dir: &Path) -> Catalog {
        let catalog = Catalog::open(dir).unwrap();
        catalog
            .with_conn(|conn| {
                write::add_art(
                    conn,
                    &AddArtInput {
                        title: "Cat".to_string(),
                        content: "=^..^=".to_string(),
                        category_ids: vec![],
                        nsfw: false,
                    },
                )
            })
            .unwrap();
        catalog
    }

    #[test]
    fn open_creates_the_database_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let first = Catalog::open(dir.path()).unwrap();
        assert_eq!(
            first.with_conn(schema::current_version).unwrap(),
            schema::CURRENT_VERSION
        );
        drop(first);
        let second = Catalog::open(dir.path()).unwrap();
        assert_eq!(
            second.with_conn(schema::current_version).unwrap(),
            schema::CURRENT_VERSION
        );
        assert!(dir.path().join("textdrop.db").exists());
    }

    #[test]
    fn wal_mode_is_active_for_a_file_database() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::open(dir.path()).unwrap();
        let mode = catalog
            .with_conn(|conn| {
                conn.query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
                    .map_err(AppError::from)
            })
            .unwrap();
        assert_eq!(mode, "wal");
    }

    /// Regression: the snapshot used to be `fs::copy` of the `.db` file, which
    /// in WAL mode can miss every page still sitting in `-wal`. `VACUUM INTO`
    /// must produce a standalone database that already contains the commit.
    #[test]
    fn snapshot_is_a_readable_standalone_database() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = catalog_with_one_art(dir.path());

        snapshot_before_migration(&catalog, dir.path(), 1).unwrap();

        let backup = dir.path().join("textdrop.db.pre-v1");
        assert!(backup.exists());
        let restored = Connection::open(&backup).unwrap();
        let titles: Vec<String> = restored
            .prepare("SELECT title FROM arts")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(titles, vec!["Cat".to_string()]);
    }

    #[test]
    fn snapshot_is_idempotent_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = catalog_with_one_art(dir.path());
        snapshot_before_migration(&catalog, dir.path(), 1).unwrap();
        let backup = dir.path().join("textdrop.db.pre-v1");
        let before = fs::read(&backup).unwrap();

        // More work lands after the snapshot; a second call must keep the
        // earlier image rather than replace it with a newer state.
        catalog
            .with_conn(|conn| {
                write::add_art(
                    conn,
                    &AddArtInput {
                        title: "Later".to_string(),
                        content: "(^_^)".to_string(),
                        category_ids: vec![],
                        nsfw: false,
                    },
                )
            })
            .unwrap();
        snapshot_before_migration(&catalog, dir.path(), 1).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), before);
    }

    #[test]
    fn a_newer_schema_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::open(dir.path()).unwrap();
        catalog
            .with_conn(|conn| {
                conn.execute(
                    "INSERT INTO schema_version (version, applied_at) VALUES (?1, 0)",
                    [schema::CURRENT_VERSION + 1],
                )
                .map_err(AppError::from)?;
                Ok(())
            })
            .unwrap();
        drop(catalog);
        let reopened = Catalog::open(dir.path());
        assert!(matches!(reopened, Err(AppError::Db(_))));
    }
}
