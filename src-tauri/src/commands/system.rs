//! Системные команды: диагностика IPC и жизненный цикл окна.

use crate::error::AppError;

/// Проверка живости IPC-канала (используется тестами контракта и dev-логам).
#[tauri::command]
pub async fn ping() -> String {
    "pong".to_string()
}

/// Версия бинарника: нужна экрану «О программе» и логам инцидентов.
#[tauri::command]
pub async fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Показать главное окно после splash-экрана фронтенда.
///
/// Окно стартует невидимым (`visible: false` в tauri.conf.json), чтобы пользователь
/// не видел пустую webview-рамку: фронтенд сам зовёт команду, когда splash дорисован
/// и store гидратирован.
#[tauri::command]
pub async fn show_main_window(window: tauri::Window) -> Result<(), AppError> {
    window
        .show()
        .map_err(|e| AppError::Internal(format!("не удалось показать окно: {e}")))?;
    window
        .set_focus()
        .map_err(|e| AppError::Internal(format!("не удалось фокусировать окно: {e}")))?;
    Ok(())
}
