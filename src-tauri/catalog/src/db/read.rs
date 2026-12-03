//! Catalog reads: categories, search, a single work, similar work.
//!
//! Search is `LIKE` over a case-folded key that covers title, author and
//! content. The folding happens in Rust (`model::text_key`) because SQLite
//! `LIKE` and `lower()` handle ASCII only: a Russian title was previously
//! invisible to a lower-case query. FTS5 `unicode61` is still not used — it
//! does not tokenize the Korean titles of the source (docs/ARCHITECTURE.md).
//!
//! Every page is fetched in a fixed number of statements — one count, one row
//! query, one category query — regardless of page size. The previous
//! implementation issued a `get` plus a `categories_of` per row, so a 48-item
//! page cost ~97 round trips through the same mutex.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};

use super::model::{ArtDto, CategoryDto, SearchPageDto, SearchParamsDto, SortOrder};
use crate::error::AppError;

/// Columns of `arts` in the order [`row_to_art`] reads them.
const ART_COLUMNS: &str =
    "id, title, content, author, copies, source_copies, favorite, origin, nsfw, created_at, added_at";

/// Default page size when the caller does not ask for one.
const DEFAULT_LIMIT: i64 = 48;
/// Hard page cap: also bounds the generated `IN (…)` placeholder list.
const MAX_LIMIT: i64 = 200;
/// Hard cap for the "similar" rail.
const MAX_SIMILAR: i64 = 24;

/// Every category: catalog chips and the Add screen selects.
pub fn categories(conn: &Connection) -> Result<Vec<CategoryDto>, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, slug, title, kind, sort FROM categories ORDER BY kind, sort, title")
        .map_err(|e| AppError::Db(format!("prepare categories: {e}")))?;
    let rows = stmt
        .query_map([], row_to_category)
        .map_err(|e| AppError::Db(format!("query categories: {e}")))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read categories: {e}")))
}

/// One page of the catalog with filters and ordering.
pub fn search(conn: &Connection, params: &SearchParamsDto) -> Result<SearchPageDto, AppError> {
    let mut where_sql = String::from("WHERE 1 = 1");
    let mut args: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if !params.include_nsfw.unwrap_or(false) {
        where_sql.push_str(" AND nsfw = 0");
    }
    if let Some(query) = params
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
        // One bound parameter: the key already contains title, author and body.
        where_sql.push_str(" AND search_text LIKE ? ESCAPE '\\'");
        args.push(Box::new(format!(
            "%{}%",
            escape_like(&super::model::text_key(query))
        )));
    }
    if let Some(author) = params
        .author
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty())
    {
        where_sql.push_str(" AND author_key LIKE ? ESCAPE '\\'");
        args.push(Box::new(format!(
            "%{}%",
            escape_like(&super::model::text_key(author))
        )));
    }
    if let Some(origin) = params.origin {
        where_sql.push_str(" AND origin = ?");
        args.push(Box::new(origin.as_str().to_string()));
    }
    if params.favorite.unwrap_or(false) {
        where_sql.push_str(" AND favorite = 1");
    }
    if let Some(category_id) = params.category_id {
        where_sql.push_str(
            " AND EXISTS (SELECT 1 FROM art_categories ac
                          WHERE ac.art_id = arts.id AND ac.category_id = ?)",
        );
        args.push(Box::new(category_id));
    }

    let order = match params.sort.unwrap_or_default() {
        SortOrder::New => "ORDER BY added_at DESC, id DESC",
        SortOrder::Popular => "ORDER BY (copies + source_copies) DESC, added_at DESC, id DESC",
        SortOrder::Title => "ORDER BY title_key ASC, id ASC",
    };

    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = params.offset.unwrap_or(0).max(0);

    let total: i64 = {
        let sql = format!("SELECT COUNT(*) FROM arts {where_sql}");
        conn.query_row(&sql, refs(&args).as_slice(), |row| row.get(0))
            .map_err(|e| AppError::Db(format!("count search: {e}")))?
    };

    let sql = format!("SELECT {ART_COLUMNS} FROM arts {where_sql} {order} LIMIT ? OFFSET ?");
    args.push(Box::new(limit));
    args.push(Box::new(offset));
    let items = query_arts(conn, &sql, &args)?;

    Ok(SearchPageDto { items, total })
}

/// Full card of one work, or `None` when the id does not exist.
pub fn get(conn: &Connection, id: i64) -> Result<Option<ArtDto>, AppError> {
    let sql = format!("SELECT {ART_COLUMNS} FROM arts WHERE id = ?1");
    let args: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(id)];
    Ok(query_arts(conn, &sql, &args)?.into_iter().next())
}

/// Category by slug: deduplicates the dictionary during seeding and user
/// creation.
pub fn category_by_slug(conn: &Connection, slug: &str) -> Result<Option<CategoryDto>, AppError> {
    conn.query_row(
        "SELECT id, slug, title, kind, sort FROM categories WHERE slug = ?1",
        [slug],
        row_to_category,
    )
    .optional()
    .map_err(|e| AppError::Db(format!("category_by_slug {slug}: {e}")))
}

/// Categories of one work: card chips and the Add screen.
pub fn categories_of(conn: &Connection, art_id: i64) -> Result<Vec<CategoryDto>, AppError> {
    Ok(categories_for(conn, &[art_id])?
        .remove(&art_id)
        .unwrap_or_default())
}

/// Similar work: shared categories, closest by number of overlaps.
pub fn similar(conn: &Connection, id: i64, limit: i64) -> Result<Vec<ArtDto>, AppError> {
    let limit = limit.clamp(1, MAX_SIMILAR);
    let mut stmt = conn
        .prepare(
            "SELECT a.id, COUNT(*) AS overlap
             FROM arts a JOIN art_categories ac ON ac.art_id = a.id
             WHERE a.id != ?1
               AND ac.category_id IN (SELECT category_id FROM art_categories WHERE art_id = ?1)
             GROUP BY a.id
             ORDER BY overlap DESC, (a.copies + a.source_copies) DESC, a.id DESC
             LIMIT ?2",
        )
        .map_err(|e| AppError::Db(format!("prepare similar: {e}")))?;
    let ids: Vec<i64> = stmt
        .query_map([id, limit], |row| row.get(0))
        .map_err(|e| AppError::Db(format!("query similar: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read similar: {e}")))?;

    let mut by_id = arts_by_ids(conn, &ids)?;
    // Preserve the overlap ranking: the hydration query has no ORDER BY.
    Ok(ids
        .into_iter()
        .filter_map(|art_id| by_id.remove(&art_id))
        .collect())
}

/// Seeding summary: how many works came from the source, and when the first
/// one landed.
pub fn seed_stats(conn: &Connection) -> Result<(i64, Option<i64>), AppError> {
    conn.query_row(
        "SELECT COUNT(*), MIN(added_at) FROM arts WHERE origin = 'seed'",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .map_err(|e| AppError::Db(format!("seed stats: {e}")))
}

/// Run an `ART_COLUMNS` query and hydrate categories in one extra statement.
fn query_arts(
    conn: &Connection,
    sql: &str,
    args: &[Box<dyn rusqlite::types::ToSql>],
) -> Result<Vec<ArtDto>, AppError> {
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| AppError::Db(format!("prepare arts: {e}")))?;
    let mut items: Vec<ArtDto> = stmt
        .query_map(refs(args).as_slice(), row_to_art)
        .map_err(|e| AppError::Db(format!("query arts: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read arts: {e}")))?;

    let ids: Vec<i64> = items.iter().map(|art| art.id).collect();
    let mut categories = categories_for(conn, &ids)?;
    for art in &mut items {
        art.categories = categories.remove(&art.id).unwrap_or_default();
    }
    Ok(items)
}

/// Fetch works by id, keyed for the caller to order. Empty input is a no-op:
/// SQLite has no empty `IN ()` list.
fn arts_by_ids(conn: &Connection, ids: &[i64]) -> Result<HashMap<i64, ArtDto>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!(
        "SELECT {ART_COLUMNS} FROM arts WHERE id IN ({})",
        placeholders(ids.len())
    );
    let args: Vec<Box<dyn rusqlite::types::ToSql>> =
        ids.iter().map(|id| Box::new(*id) as _).collect();
    Ok(query_arts(conn, &sql, &args)?
        .into_iter()
        .map(|art| (art.id, art))
        .collect())
}

/// Categories for a set of works in one statement, grouped by art id.
fn categories_for(
    conn: &Connection,
    art_ids: &[i64],
) -> Result<HashMap<i64, Vec<CategoryDto>>, AppError> {
    let mut grouped: HashMap<i64, Vec<CategoryDto>> = HashMap::new();
    if art_ids.is_empty() {
        return Ok(grouped);
    }
    let sql = format!(
        "SELECT ac.art_id, c.id, c.slug, c.title, c.kind, c.sort
         FROM art_categories ac JOIN categories c ON c.id = ac.category_id
         WHERE ac.art_id IN ({})
         ORDER BY c.kind, c.title",
        placeholders(art_ids.len())
    );
    let args: Vec<Box<dyn rusqlite::types::ToSql>> =
        art_ids.iter().map(|id| Box::new(*id) as _).collect();
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Db(format!("prepare categories_for: {e}")))?;
    let mut rows = stmt
        .query(refs(&args).as_slice())
        .map_err(|e| AppError::Db(format!("query categories_for: {e}")))?;
    while let Some(row) = rows
        .next()
        .map_err(|e| AppError::Db(format!("read categories_for: {e}")))?
    {
        let art_id: i64 = row
            .get(0)
            .map_err(|e| AppError::Db(format!("categories_for art_id: {e}")))?;
        let category = CategoryDto {
            id: row
                .get(1)
                .map_err(|e| AppError::Db(format!("categories_for id: {e}")))?,
            slug: row
                .get(2)
                .map_err(|e| AppError::Db(format!("categories_for slug: {e}")))?,
            title: row
                .get(3)
                .map_err(|e| AppError::Db(format!("categories_for title: {e}")))?,
            kind: row
                .get(4)
                .map_err(|e| AppError::Db(format!("categories_for kind: {e}")))?,
            sort: row
                .get(5)
                .map_err(|e| AppError::Db(format!("categories_for sort: {e}")))?,
        };
        grouped.entry(art_id).or_default().push(category);
    }
    Ok(grouped)
}

/// `?,?,?` for a bound `IN (…)` list. Only the placeholder count is
/// interpolated; every value stays a bound parameter.
fn placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count)
        .collect::<Vec<_>>()
        .join(",")
}

/// Borrow boxed parameters as the trait-object slice rusqlite expects.
fn refs(args: &[Box<dyn rusqlite::types::ToSql>]) -> Vec<&dyn rusqlite::types::ToSql> {
    args.iter().map(|a| a.as_ref()).collect()
}

fn row_to_category(row: &rusqlite::Row<'_>) -> rusqlite::Result<CategoryDto> {
    Ok(CategoryDto {
        id: row.get(0)?,
        slug: row.get(1)?,
        title: row.get(2)?,
        kind: row.get(3)?,
        sort: row.get(4)?,
    })
}

fn row_to_art(row: &rusqlite::Row<'_>) -> rusqlite::Result<ArtDto> {
    Ok(ArtDto {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        author: row.get(3)?,
        copies: row.get(4)?,
        source_copies: row.get(5)?,
        favorite: row.get::<_, i64>(6)? != 0,
        origin: row.get(7)?,
        nsfw: row.get::<_, i64>(8)? != 0,
        created_at: row.get(9)?,
        added_at: row.get(10)?,
        categories: Vec::new(),
    })
}

/// Escape `LIKE` metacharacters: a user's `%` is a literal, not a wildcard.
fn escape_like(pattern: &str) -> String {
    pattern
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_metacharacters_are_escaped() {
        assert_eq!(escape_like("100%"), "100\\%");
        assert_eq!(escape_like("a_b"), "a\\_b");
        assert_eq!(escape_like("a\\b"), "a\\\\b");
    }

    #[test]
    fn placeholder_list_matches_the_bound_value_count() {
        assert_eq!(placeholders(1), "?");
        assert_eq!(placeholders(3), "?,?,?");
    }
}
