//! HTTP-клиент источника: страница выдачи и словарь тегов (WP REST).
//!
//! Тела артов REST не отдаёт (`content.rendered = null`, ACF пуст), поэтому
//! контент берётся из вёрстки `/browse/`, а словарь тегов — из REST: там
//! стабильные id, которыми размечены карточки (`data-terms`).

use serde_json::Value;

use crate::error::AppError;

/// Страница выдачи: все карточки каталога источника (пагинации нет).
const BROWSE_URL: &str = "https://valoranttextart.com/browse/";
/// Словарь тегов CPT `textart`: id, имя, счётчик работ.
const TAGS_URL: &str = "https://valoranttextart.com/wp-json/wp/v2/textart-tag";

/// Пользовательский агент честный: парсинг разрешён авторами сайта
/// (публичная выдача без авторизации), но сайт должен видеть кто мы.
const USER_AGENT: &str = concat!("TextDrop/", env!("CARGO_PKG_VERSION"), " (desktop seed)");

fn client() -> Result<reqwest::Client, AppError> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| AppError::SeedNetwork(format!("не удалось собрать HTTP-клиент: {e}")))
}

/// HTML страницы выдачи целиком.
pub async fn fetch_browse() -> Result<String, AppError> {
    let response = client()?
        .get(BROWSE_URL)
        .send()
        .await
        .map_err(|e| AppError::SeedNetwork(format!("источник не ответил: {e}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(AppError::SeedNetwork(format!(
            "источник ответил статусом {status}"
        )));
    }
    response
        .text()
        .await
        .map_err(|e| AppError::SeedNetwork(format!("тело страницы не читается: {e}")))
}

/// Словарь тегов: (id, имя, счётчик работ). Пустой словарь — ошибка разбора,
/// а не тихий ноль: карточки без имён тегов потеряли бы категории.
pub async fn fetch_tags() -> Result<Vec<(i64, String, i64)>, AppError> {
    let response = client()?
        .get(TAGS_URL)
        .query(&[("per_page", "100")])
        .send()
        .await
        .map_err(|e| AppError::SeedNetwork(format!("REST тегов не ответил: {e}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(AppError::SeedNetwork(format!(
            "REST тегов ответил статусом {status}"
        )));
    }
    let payload: Value = response
        .json()
        .await
        .map_err(|e| AppError::SeedNetwork(format!("JSON тегов не читается: {e}")))?;
    let items = payload
        .as_array()
        .ok_or_else(|| AppError::SeedParse("REST тегов вернул не массив".to_string()))?;

    let mut tags = Vec::with_capacity(items.len());
    for item in items {
        let id = item.get("id").and_then(Value::as_i64);
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let count = item.get("count").and_then(Value::as_i64).unwrap_or(0);
        match (id, name) {
            (Some(id), Some(name)) => tags.push((id, name.to_string(), count)),
            _ => tracing::warn!("тег источника без id или имени пропущен: {item}"),
        }
    }
    if tags.is_empty() {
        return Err(AppError::SeedParse(
            "словарь тегов источника пуст".to_string(),
        ));
    }
    Ok(tags)
}
