//! Единый тип ошибки приложения и её IPC-контракт.
//!
//! Фронтенд не парсит строки ошибок: каждая ошибка несёт стабильный `code`
//! (зеркало `ERROR_CODES` в `src/api/contracts.ts`), по которому UI выбирает
//! локализованное сообщение. Сериализация — объект `{code, message, details}`,
//! именно эту форму Tauri передаёт в `reject` промиса `invoke`.

use serde::ser::{SerializeMap, Serializer};

/// Ошибка приложения: домен IPC и сервисов.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Ошибка локальной базы каталога (SQLite).
    #[error("database error: {0}")]
    Db(String),
    /// Входные данные команды не прошли валидацию.
    #[error("validation error: {0}")]
    Validation(String),
    /// Запрошенная сущность не найдена.
    #[error("not found: {0}")]
    NotFound(String),
    /// Сеть недоступна или источник не ответил при сидировании.
    #[error("seed network error: {0}")]
    SeedNetwork(String),
    /// Страница источника не разобрана: изменилась вёрстка или пустая выдача.
    #[error("seed parse error: {0}")]
    SeedParse(String),
    /// Внутренняя ошибка без отдельного домена.
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    /// Стабильный код ошибки для контракта фронтенда.
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Db(_) => "DB_ERROR",
            AppError::Validation(_) => "VALIDATION",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::SeedNetwork(_) => "SEED_NETWORK",
            AppError::SeedParse(_) => "SEED_PARSE",
            AppError::Internal(_) => "INTERNAL",
        }
    }
}

/// В IPC ошибка уходит объектом `{code, message, details}`: фронтенд строит
/// `ApiError` по этим полям без разбора текста сообщения.
impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(3))?;
        map.serialize_entry("code", &self.code())?;
        map.serialize_entry("message", &self.to_string())?;
        map.serialize_entry("details", &None::<String>)?;
        map.end()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        AppError::Db(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_frontend_contract() {
        assert_eq!(AppError::Db("x".into()).code(), "DB_ERROR");
        assert_eq!(AppError::Validation("x".into()).code(), "VALIDATION");
        assert_eq!(AppError::NotFound("x".into()).code(), "NOT_FOUND");
        assert_eq!(AppError::SeedNetwork("x".into()).code(), "SEED_NETWORK");
        assert_eq!(AppError::SeedParse("x".into()).code(), "SEED_PARSE");
        assert_eq!(AppError::Internal("x".into()).code(), "INTERNAL");
    }

    #[test]
    fn serializes_as_code_message_details() {
        let json = serde_json::to_value(AppError::NotFound("арт 7".into())).unwrap();
        assert_eq!(json["code"], "NOT_FOUND");
        assert_eq!(json["details"], serde_json::Value::Null);
        assert!(json["message"].as_str().unwrap().contains("арт 7"));
    }
}
