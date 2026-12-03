//! The application error type and its IPC contract.
//!
//! The frontend never parses error strings: every error carries a stable
//! `code` (mirrored by `ERROR_CODES` in `src/api/contracts.ts`) that the UI
//! maps to a localized message. Serialization is the object
//! `{code, message, details}` — exactly the shape Tauri puts into the
//! `invoke` promise rejection.
//!
//! `message` is developer-facing diagnostics (logs, bug reports). It is not
//! shown to users verbatim: the UI renders `errors.<code>` from the locale
//! dictionaries and only falls back to the message when a code is unknown.

use serde::ser::{SerializeMap, Serializer};

/// Application error: the IPC and service domain.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Local catalog database (SQLite) failure.
    #[error("database error: {0}")]
    Db(String),
    /// Command input failed validation.
    #[error("validation error: {0}")]
    Validation(String),
    /// The requested entity does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The network is unavailable or the source did not answer during seeding.
    #[error("seed network error: {0}")]
    SeedNetwork(String),
    /// The source page could not be parsed: the layout changed or it is empty.
    #[error("seed parse error: {0}")]
    SeedParse(String),
    /// Internal failure without a domain of its own.
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    /// Stable error code for the frontend contract.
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

/// Over IPC an error is the object `{code, message, details}`: the frontend
/// builds an `ApiError` from these fields without parsing the message text.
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
        let json = serde_json::to_value(AppError::NotFound("art 7".into())).unwrap();
        assert_eq!(json["code"], "NOT_FOUND");
        assert_eq!(json["details"], serde_json::Value::Null);
        assert!(json["message"].as_str().unwrap().contains("art 7"));
    }
}
