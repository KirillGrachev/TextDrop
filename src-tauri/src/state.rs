//! Состояние приложения: база каталога и флаги сидирования.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use crate::error::AppError;
use crate::services::db::Catalog;

/// Разделяемое состояние Tauri: Cheap-clone поля (`Catalog` внутри `Arc`).
pub struct AppState {
    /// Локальная база каталога.
    pub catalog: Catalog,
    /// Идёт ли сидирование прямо сейчас: защищает от параллельных прогонов.
    pub seed_running: AtomicBool,
    /// Сообщение последней неудачной попытки сидирования (для баннера и статуса).
    pub last_seed_error: Mutex<Option<String>>,
}

impl AppState {
    /// Открыть базу в каталоге данных приложения и собрать состояние.
    pub fn open(data_dir: &Path) -> Result<Self, AppError> {
        Ok(Self {
            catalog: Catalog::open(data_dir)?,
            seed_running: AtomicBool::new(false),
            last_seed_error: Mutex::new(None),
        })
    }
}
