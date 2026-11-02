//! Прикладные сервисы TextDrop:
//! - [`db`] — локальный каталог на SQLite с миграциями;
//! - [`seed`] — стартовое наполнение с valoranttextart.com (WP REST + разбор страницы).

pub mod db;
pub mod seed;
