//! Storage-layer DTOs: the shapes that cross IPC unchanged.
//!
//! `rename_all = "camelCase"` is mirrored in `src/api/contracts.ts`. Those two
//! files are the only places the contract exists; `scripts/check-contracts.mjs`
//! fails the build when they drift.
//!
//! Closed sets (category kind, sort order) are enums rather than strings, so
//! an impossible value cannot be constructed on either side of the boundary.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// What a category is: a source art type, a source region tag, or user-made.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    /// Art type tag from the source (Cartoon, Text, NSFW, …).
    Type,
    /// Region tag from the source (Korea, Brazil, …).
    Region,
    /// Created by the user in the Add screen.
    Custom,
}

impl CategoryKind {
    /// The exact token stored in the `categories.kind` CHECK constraint.
    pub fn as_str(self) -> &'static str {
        match self {
            CategoryKind::Type => "type",
            CategoryKind::Region => "region",
            CategoryKind::Custom => "custom",
        }
    }
}

impl std::str::FromStr for CategoryKind {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "type" => Ok(CategoryKind::Type),
            "region" => Ok(CategoryKind::Region),
            "custom" => Ok(CategoryKind::Custom),
            other => Err(AppError::Db(format!("unknown category kind: {other}"))),
        }
    }
}

impl FromSql for CategoryKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|_| FromSqlError::Other("unknown category kind".into()))
    }
}

impl ToSql for CategoryKind {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

/// Catalog ordering. `Popular` is the default: most copied first.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    /// Most copied first, newest breaks ties.
    #[default]
    Popular,
    /// Most recently added first.
    New,
}

/// A catalog category: a source tag (type/region) or a user one (custom).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub kind: CategoryKind,
    pub sort: i64,
}

/// A work in full form: content for `<pre>` plus its category chips.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArtDto {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author: Option<String>,
    pub copies: i64,
    pub nsfw: bool,
    pub created_at: Option<i64>,
    pub added_at: i64,
    pub categories: Vec<CategoryDto>,
}

/// Catalog query parameters (the `search_arts` command contract).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchParamsDto {
    pub query: Option<String>,
    pub category_id: Option<i64>,
    pub sort: Option<SortOrder>,
    /// Include NSFW work. Without the flag the result set is strictly safe.
    pub include_nsfw: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// One page of results plus the exact total number of matches.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPageDto {
    pub items: Vec<ArtDto>,
    pub total: i64,
}

/// Request to add a user work.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddArtInput {
    pub title: String,
    pub content: String,
    pub category_ids: Vec<i64>,
    pub nsfw: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_tokens_match_the_schema_check_constraint() {
        for kind in [
            CategoryKind::Type,
            CategoryKind::Region,
            CategoryKind::Custom,
        ] {
            assert_eq!(kind.as_str().parse::<CategoryKind>().unwrap(), kind);
            let json = serde_json::to_value(kind).unwrap();
            assert_eq!(json, serde_json::json!(kind.as_str()));
        }
        assert!("nope".parse::<CategoryKind>().is_err());
    }

    #[test]
    fn sort_order_defaults_to_popular_and_serializes_lowercase() {
        assert_eq!(SortOrder::default(), SortOrder::Popular);
        assert_eq!(serde_json::to_value(SortOrder::New).unwrap(), "new");
        let params: SearchParamsDto = serde_json::from_value(serde_json::json!({
            "query": "cat", "sort": "new", "includeNsfw": true, "limit": 10
        }))
        .unwrap();
        assert_eq!(params.sort, Some(SortOrder::New));
        assert_eq!(params.category_id, None);
    }

    #[test]
    fn unknown_sort_order_is_rejected_not_silently_defaulted() {
        let result: Result<SearchParamsDto, _> =
            serde_json::from_value(serde_json::json!({ "sort": "cheapest" }));
        assert!(result.is_err());
    }
}
