//! Локальная база каталога: SQLite с последовательными миграциями.
//!
//! В отличие от перестраиваемого кэша PhoneBook, здесь в одной базе живут
//! сид-контент и пользовательские работы, поэтому схема версионируется
//! таблицей `schema_version`, а перед миграцией файл базы копируется
//! в резервную копию `textdrop.db.pre-vN` (см. [`Catalog::open`]).

pub mod model;
pub mod read;
pub mod schema;
pub mod write;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::AppError;

///Handle локальной базы: дешёвое клонирование через `Arc`, блокировка
/// короткая — на одну транзакцию/запрос, долгие операции уводит вызывающий
/// в `spawn_blocking` (см. `commands::run_blocking`).
#[derive(Clone)]
pub struct Catalog {
    conn: Arc<Mutex<Connection>>,
}

impl Catalog {
    /// Открыть (или создать) базу в каталоге данных приложения и применить миграции.
    pub fn open(dir: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(dir)
            .map_err(|e| AppError::Db(format!("не удалось создать каталог базы: {e}")))?;
        let path = dir.join("textdrop.db");

        let conn = Connection::open(&path)
            .map_err(|e| AppError::Db(format!("не удалось открыть базу: {e}")))?;

        // Внешние ключи SQLite выключены по умолчанию: без этой прагмы
        // ON DELETE CASCADE на связях арта просто не работал бы.
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| AppError::Db(format!("pragma foreign_keys: {e}")))?;
        // WAL: фоновое сидирование не блокирует чтение из UI.
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| AppError::Db(format!("pragma journal_mode: {e}")))?;

        let catalog = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Резервная копия ДО миграции: пользовательские работы не должны
        // погибать из-за ошибки в миграции или отката версии приложения.
        let version = catalog.with_conn(schema::current_version)?;
        if version > 0 && version < schema::CURRENT_VERSION {
            let backup = dir.join(format!("textdrop.db.pre-v{}", schema::CURRENT_VERSION));
            fs::copy(&path, &backup).map_err(|e| {
                AppError::Db(format!("не удалось создать резервную копию базы: {e}"))
            })?;
            tracing::info!("резервная копия базы перед миграцией: {}", backup.display());
        }

        catalog.with_conn(schema::migrate)?;
        Ok(catalog)
    }

    /// Открыть базу в памяти: тесты слоя без файловой системы.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| AppError::Db(format!("не удалось открыть базу в памяти: {e}")))?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| AppError::Db(format!("pragma foreign_keys: {e}")))?;
        let catalog = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        catalog.with_conn(schema::migrate)?;
        Ok(catalog)
    }

    /// Выполнить работу на соединении под короткой блокировкой.
    pub fn with_conn<F, T>(&self, job: F) -> Result<T, AppError>
    where
        F: FnOnce(&Connection) -> Result<T, AppError>,
    {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("блокировка базы отравлена".to_string()))?;
        job(&conn)
    }
}
