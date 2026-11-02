//! TextDrop — локальный каталог текстового арта.
//!
//! Крейт собран как библиотека `app_lib` с тонким бинарником (`main.rs`):
//! вся логика (БД, сидирование, IPC-команды) живёт здесь и доступна тестам.
//!
//! Слои:
//! - [`commands`] — тонкие IPC-команды Tauri, только валидация и вызов сервисов;
//! - [`services`] — прикладная логика: база каталога, сидирование источника;
//! - [`error`] — единый тип ошибки с кодом для контракта фронтенда.

pub mod commands;
pub mod error;
pub mod services;

/// Инициализация трейсинга и сборка окна приложения.
///
/// Фильтр логов по умолчанию `textdrop=debug,info`: наши модули шумные в отладке,
/// чужие крейты — только с info и выше. Переопределяется переменной `RUST_LOG`.
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("textdrop=debug,info")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
            commands::system::app_version,
            commands::system::show_main_window,
        ])
        .run(tauri::generate_context!())
        .expect("ошибка запуска TextDrop");
}
