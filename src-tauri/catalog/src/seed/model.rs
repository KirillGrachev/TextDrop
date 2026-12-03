//! Seeding domain types: parsed source cards and the DTOs the UI consumes.
//!
//! These live with the seed service rather than in `db::model` because they
//! describe the source and the seeding run, not the storage layout.

use serde::{Deserialize, Serialize};

use crate::db::model::CategoryKind;

/// A source tag in category form: its name and what kind of category it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedTag {
    pub title: String,
    pub kind: CategoryKind,
}

/// A parsed source card, before it is written to the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedArt {
    pub post_id: i64,
    pub title: String,
    pub content: String,
    pub author: Option<String>,
    pub copies: i64,
    pub created_at: Option<i64>,
    pub tags: Vec<SeedTag>,
    pub nsfw: bool,
}

/// Seeding outcome: how many works were added and how many refreshed.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeedSummaryDto {
    pub inserted: i64,
    pub updated: i64,
    pub total: i64,
}

/// Seeding phase as reported to the UI.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SeedState {
    /// Nothing seeded yet and no run in flight.
    Empty,
    /// A run is in flight.
    Running,
    /// The catalog holds seeded work.
    Done,
    /// The last run failed.
    Error,
}

/// Seeding status for the UI (first-run overlay and retry banner).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeedStatusDto {
    pub state: SeedState,
    pub total: i64,
    pub seeded: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeded_at: Option<i64>,
}

/// Phase of a live `seed` channel event.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SeedEventState {
    Started,
    Progress,
    Finished,
    Error,
}

/// A live event on the `seed` channel. Absent fields are omitted, matching the
/// optional members of the TypeScript contract.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeedEventDto {
    pub state: SeedEventState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl SeedEventDto {
    /// Event with a phase only.
    pub fn phase(state: SeedEventState) -> Self {
        Self {
            state,
            fetched: None,
            total: None,
            message: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_omits_absent_fields() {
        let json = serde_json::to_value(SeedEventDto::phase(SeedEventState::Started)).unwrap();
        assert_eq!(json, serde_json::json!({ "state": "started" }));
    }

    #[test]
    fn status_uses_camel_case_and_lowercase_phase() {
        let json = serde_json::to_value(SeedStatusDto {
            state: SeedState::Done,
            total: 3,
            seeded: 3,
            last_error: None,
            seeded_at: Some(1),
        })
        .unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "state": "done", "total": 3, "seeded": 3, "seededAt": 1 })
        );
    }
}
