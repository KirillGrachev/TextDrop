//! TextDrop — локальный каталог текстового арта.
//!
//! Крейт собран как библиотека `app_lib` с тонким бинарником (`main.rs`):
//! вся логика (БД, сидирование, IPC-команды) живёт здесь и доступна тестам.
//!
//! Слои:
//! - [`commands`] — тонкие IPC-команды Tauri, только валидация и вызов сервисов;
//! - [`services`] — прикладная логика: база каталога, сидирование источника;
//! - [`state`] — разделяемое состояние: база и флаги сидирования;
//! - [`error`] — единый тип ошибки с кодом для контракта фронтенда.

pub mod commands;
pub mod error;
pub mod services;
pub mod state;

use tauri::Manager;

/// Setup окна: состояние с базой и фоновый первый сид.
///
/// Вынесен в отдельную функцию ради явного типа ошибки (`Box<dyn Error>`),
/// который требует контракт `setup`: в лямбде вывод типа спотыкается о `?`.
fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("каталог данных приложения недоступен: {e}"))?;
    app.manage(state::AppState::open(&data_dir).map_err(|e| e.to_string())?);

    // Первый запуск: каталог пуст — наполняем с источника в фоне,
    // UI в это время показывает оверлей по событиям канала `seed`.
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<state::AppState>();
        let seeded = state
            .catalog
            .with_conn(services::db::read::seed_stats)
            .map(|(seeded, _)| seeded)
            .unwrap_or(0);
        if seeded == 0 {
            tracing::info!("первый запуск: стартовое сидирование каталога");
            if let Err(error) = commands::seed::run_seed_background(handle).await {
                tracing::error!("первое сидирование не удалось: {error}");
            }
        }
    });
    Ok(())
}

/// Инициализация трейсинга, сборка окна, состояние и первый сид.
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
        .setup(|app| setup_app(app))
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
            commands::system::app_version,
            commands::system::show_main_window,
            commands::categories::list_categories,
            commands::categories::create_category,
            commands::arts::search_arts,
            commands::arts::get_art,
            commands::arts::list_similar,
            commands::arts::report_copy,
            commands::arts::add_art,
            commands::seed::seed_status,
            commands::seed::seed_run,
        ])
        .run(tauri::generate_context!())
        .expect("ошибка запуска TextDrop");
}
