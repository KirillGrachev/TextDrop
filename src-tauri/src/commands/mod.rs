//! IPC-команды Tauri: тонкий слой между UI и сервисами.
//!
//! Правило слоя: команда не содержит прикладной логики — только валидация
//! входа, вызов сервиса и преобразование ошибки в [`crate::error::AppError`].
//! Блокирующая работа (SQLite) выполняется вне главного потока окна.

pub mod arts;
pub mod categories;
pub mod seed;
pub mod system;

use crate::error::AppError;

/// Выполнить блокирующую работу вне главного потока.
///
/// В Tauri v2 **синхронные** команды исполняются на главном потоке окна
/// (цикл событий окна/WebView). Ожидание мьютекса базы в такой команде
/// замораживает всё окно: не печатает ввод, не тянется за заголовок.
/// Поэтому все команды, обращающиеся к SQLite, обёрнуты в `spawn_blocking`:
/// главный поток лишь ждёт готовый результат в async-задаче.
pub(crate) async fn run_blocking<F, T>(job: F) -> Result<T, AppError>
where
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| AppError::Internal(format!("блокирующая задача завершилась аварией: {e}")))?
}
