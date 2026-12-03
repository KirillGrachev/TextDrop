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

/// Where a work came from: the source seed or the user's own collection.
///
/// Only `local` work may be edited or deleted from the interface; seeded rows
/// are refreshed by the next run and would lose the edit anyway.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArtOrigin {
    /// Parsed from the source listing.
    Seed,
    /// Added by the user in this installation.
    Local,
}

impl ArtOrigin {
    /// The exact token stored in the `arts.origin` CHECK constraint.
    pub fn as_str(self) -> &'static str {
        match self {
            ArtOrigin::Seed => "seed",
            ArtOrigin::Local => "local",
        }
    }
}

impl std::str::FromStr for ArtOrigin {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "seed" => Ok(ArtOrigin::Seed),
            "local" => Ok(ArtOrigin::Local),
            other => Err(AppError::Db(format!("unknown art origin: {other}"))),
        }
    }
}

impl FromSql for ArtOrigin {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|_| FromSqlError::Other("unknown art origin".into()))
    }
}

impl ToSql for ArtOrigin {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

/// Case-folded search key for a piece of text.
///
/// SQLite `LIKE` folds ASCII case only, so `Кот` was never found by `кот`.
/// The folding is done here, in Rust, where Unicode is available, and stored
/// in `search_text` / `title_key` / `author_key`; the query folds its input the
/// same way. `ё` folds to `е` because Russian keyboards and habits treat them
/// as interchangeable in search.
///
/// Mirrored by `textKey` in `src/api/demo/demoBackend.ts`.
pub fn text_key(raw: &str) -> String {
    raw.to_lowercase().replace('ё', "е")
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
    /// Alphabetical by the case-folded title.
    Title,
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
    /// Copies made in this installation. Never overwritten by a seed run.
    pub copies: i64,
    /// Copy counter published by the source; 0 for the user's own work.
    pub source_copies: i64,
    /// Marked as a favourite by the user.
    pub favorite: bool,
    pub origin: ArtOrigin,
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
    /// Substring of the author name, case-folded like `query`.
    pub author: Option<String>,
    /// Restrict to seeded or to the user's own work.
    pub origin: Option<ArtOrigin>,
    /// Only favourites when true.
    pub favorite: Option<bool>,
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

/// Request to edit a user work. Seeded rows are refused: the next refresh
/// would overwrite the edit anyway.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateArtInput {
    pub title: String,
    pub content: String,
    pub category_ids: Vec<i64>,
    pub nsfw: bool,
}

/// A portable snapshot of the whole collection, written by `export_catalog`.
///
/// `format` is a fixed marker so an unrelated JSON file is refused before any
/// row is touched; `schema` is the storage version the export was made from.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogExport {
    pub format: String,
    pub schema: i64,
    pub exported_at: i64,
    pub categories: Vec<ExportCategory>,
    pub arts: Vec<ExportArt>,
}

/// A category in an export: identity is the slug, not the local id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportCategory {
    pub slug: String,
    pub title: String,
    pub kind: CategoryKind,
    pub sort: i64,
}

/// A work in an export. `source` keeps seeded rows identifiable across
/// machines; local rows carry `None` and are matched by title and content.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportArt {
    pub source: Option<String>,
    pub title: String,
    pub content: String,
    pub author: Option<String>,
    pub copies: i64,
    pub source_copies: i64,
    pub favorite: bool,
    pub origin: ArtOrigin,
    pub nsfw: bool,
    pub created_at: Option<i64>,
    pub added_at: i64,
    pub category_slugs: Vec<String>,
}

/// Outcome of an import: what landed and what was already there.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummaryDto {
    pub arts_added: i64,
    pub arts_updated: i64,
    pub categories_added: i64,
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
    fn text_key_folds_unicode_case_and_yo() {
        assert_eq!(text_key("Кот"), "кот");
        assert_eq!(text_key("ЁЖИК"), "ежик");
        assert_eq!(text_key("KOREA"), "korea");
        assert_eq!(text_key("한국"), "한국");
    }

    #[test]
    fn origin_tokens_match_the_schema_check_constraint() {
        for origin in [ArtOrigin::Seed, ArtOrigin::Local] {
            assert_eq!(origin.as_str().parse::<ArtOrigin>().unwrap(), origin);
            assert_eq!(
                serde_json::to_value(origin).unwrap(),
                serde_json::json!(origin.as_str())
            );
        }
        assert!("remote".parse::<ArtOrigin>().is_err());
    }

    #[test]
    fn unknown_sort_order_is_rejected_not_silently_defaulted() {
        let result: Result<SearchParamsDto, _> =
            serde_json::from_value(serde_json::json!({ "sort": "cheapest" }));
        assert!(result.is_err());
    }
}
