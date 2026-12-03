//! Catalog writes: user work, copy counters, seed upsert, categories.
//!
//! Every multi-row operation is one transaction with prepared statements
//! reused across rows. The seed path additionally memoizes tag slugs: the
//! source reuses ~18 tags across ~105 cards, so resolving each tag per card
//! used to issue hundreds of identical statements inside one transaction.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension};

use super::model::{
    AddArtInput, CatalogExport, CategoryDto, CategoryKind, ExportArt, ExportCategory,
    ImportSummaryDto, UpdateArtInput,
};
use super::read;
use super::schema::now_seconds;
use crate::error::AppError;
use crate::seed::model::SeedArt;

/// Limits on user input: an accidentally pasted log or binary blob must not
/// become an "art" and bloat the database. The parser shares the title limit,
/// so a seeded row and a user row are validated by the same rule.
pub const MAX_TITLE_CHARS: usize = 120;
const MAX_CONTENT_CHARS: usize = 20_000;
/// Limit on a user category name.
const MAX_CATEGORY_TITLE_CHARS: usize = 40;

/// Add a user work: validation first, then one transaction.
pub fn add_art(conn: &Connection, input: &AddArtInput) -> Result<i64, AppError> {
    let title = input.title.trim();
    let content = trim_art_content(&input.content);

    validate_art_text(title, &content)?;

    // Duplicates are harmless for the link table but must not be reported as
    // "unknown" twice, and the caller may legitimately send them.
    let requested: HashSet<i64> = input.category_ids.iter().copied().collect();
    let known = existing_category_ids(conn, &requested)?;
    let mut unknown: Vec<i64> = requested.difference(&known).copied().collect();
    if !unknown.is_empty() {
        unknown.sort_unstable();
        return Err(AppError::Validation(format!(
            "unknown categories: {unknown:?}"
        )));
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("add_art transaction: {e}")))?;
    let now = now_seconds();
    let id: i64 = tx
        .query_row(
            "INSERT INTO arts
                (source, title, content, author, copies, source_copies, favorite, nsfw,
                 origin, created_at, added_at, search_text, title_key, author_key)
             VALUES (NULL, ?1, ?2, NULL, 0, 0, 0, ?3, 'local', ?4, ?4, ?5, ?6, '')
             RETURNING id",
            rusqlite::params![
                title,
                content,
                i64::from(input.nsfw),
                now,
                super::model::text_key(&format!("{title}\n\n{content}")),
                super::model::text_key(title),
            ],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Db(format!("insert art: {e}")))?;

    {
        let mut link = tx
            .prepare("INSERT OR IGNORE INTO art_categories (art_id, category_id) VALUES (?1, ?2)")
            .map_err(|e| AppError::Db(format!("prepare art link: {e}")))?;
        let mut ordered: Vec<i64> = requested.into_iter().collect();
        ordered.sort_unstable();
        for category_id in ordered {
            link.execute(rusqlite::params![id, category_id])
                .map_err(|e| AppError::Db(format!("link category {category_id}: {e}")))?;
        }
    }
    tx.commit()
        .map_err(|e| AppError::Db(format!("commit add_art: {e}")))?;
    Ok(id)
}

/// Shared validation of a title and a body, for both adding and editing.
fn validate_art_text(title: &str, content: &str) -> Result<(), AppError> {
    if title.is_empty() {
        return Err(AppError::Validation("title must not be empty".into()));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "title is longer than {MAX_TITLE_CHARS} characters"
        )));
    }
    if content.is_empty() {
        return Err(AppError::Validation("art text must not be empty".into()));
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(AppError::Validation(format!(
            "art text is longer than {MAX_CONTENT_CHARS} characters"
        )));
    }
    Ok(())
}

/// Which of the requested category ids actually exist.
///
/// A database failure propagates: the previous implementation matched on
/// `Ok(0)` only, so a real SQLite error was indistinguishable from "category
/// exists" and let invalid input through validation.
fn existing_category_ids(
    conn: &Connection,
    requested: &HashSet<i64>,
) -> Result<HashSet<i64>, AppError> {
    if requested.is_empty() {
        return Ok(HashSet::new());
    }
    let placeholders = std::iter::repeat_n("?", requested.len())
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!("SELECT id FROM categories WHERE id IN ({placeholders})");
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Db(format!("prepare category probe: {e}")))?;
    let args: Vec<Box<dyn rusqlite::types::ToSql>> =
        requested.iter().map(|id| Box::new(*id) as _).collect();
    let refs: Vec<&dyn rusqlite::types::ToSql> = args.iter().map(|a| a.as_ref()).collect();
    let found = stmt
        .query_map(refs.as_slice(), |row| row.get::<_, i64>(0))
        .map_err(|e| AppError::Db(format!("query category probe: {e}")))?
        .collect::<Result<HashSet<i64>, _>>()
        .map_err(|e| AppError::Db(format!("read category probe: {e}")))?;
    Ok(found)
}

/// Increment the copy counter, called by the UI after a successful clipboard
/// write.
pub fn increment_copies(conn: &Connection, id: i64) -> Result<(), AppError> {
    let changed = conn
        .execute("UPDATE arts SET copies = copies + 1 WHERE id = ?1", [id])
        .map_err(|e| AppError::Db(format!("increment copies {id}: {e}")))?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("art {id} not found")));
    }
    Ok(())
}

/// Mark or unmark a work as a favourite. Works for seeded and local rows:
/// the mark is local state and survives every refresh.
pub fn set_favorite(conn: &Connection, id: i64, favorite: bool) -> Result<(), AppError> {
    let changed = conn
        .execute(
            "UPDATE arts SET favorite = ?1 WHERE id = ?2",
            rusqlite::params![i64::from(favorite), id],
        )
        .map_err(|e| AppError::Db(format!("set favorite {id}: {e}")))?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("art {id} not found")));
    }
    Ok(())
}

/// Upsert seeded works by their unique `source`. A repeat run refreshes the
/// source-owned fields (content, author, the published counter), which is how
/// an already seeded database is repaired after a parser fix.
///
/// **Local state is never overwritten.** `copies` counts copies made in this
/// installation and `favorite` is the user's mark: both are left alone. The
/// published number lands in `source_copies`, and popularity ordering uses the
/// sum. Until v2 the two shared one column, so every refresh silently reset
/// the user's statistics.
///
/// Rows that disappeared from the source are removed, and source categories
/// left without work are pruned; user work and custom categories are never
/// touched. Returns `(inserted, updated)`.
pub fn upsert_seed(conn: &Connection, arts: &[SeedArt]) -> Result<(i64, i64), AppError> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("upsert_seed transaction: {e}")))?;
    let now = now_seconds();
    let mut inserted = 0i64;
    let mut updated = 0i64;

    // Tag slugs repeat across the whole page: resolve each one once per run.
    let mut category_ids: HashMap<String, i64> = HashMap::new();
    let mut seen_sources: HashSet<String> = HashSet::with_capacity(arts.len());

    let mut insert_category = tx
        .prepare(
            "INSERT OR IGNORE INTO categories (slug, title, kind, sort) VALUES (?1, ?2, ?3, 0)",
        )
        .map_err(|e| AppError::Db(format!("prepare category insert: {e}")))?;
    let mut select_category = tx
        .prepare("SELECT id FROM categories WHERE slug = ?1")
        .map_err(|e| AppError::Db(format!("prepare category lookup: {e}")))?;
    let mut select_art = tx
        .prepare("SELECT id FROM arts WHERE source = ?1")
        .map_err(|e| AppError::Db(format!("prepare art lookup: {e}")))?;
    let mut upsert_art = tx
        .prepare(
            "INSERT INTO arts
                (source, title, content, author, copies, source_copies, favorite, nsfw,
                 origin, created_at, added_at, search_text, title_key, author_key)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, 0, ?6, 'seed', ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(source) DO UPDATE SET
                title = excluded.title,
                content = excluded.content,
                author = excluded.author,
                source_copies = excluded.source_copies,
                nsfw = excluded.nsfw,
                created_at = excluded.created_at,
                search_text = excluded.search_text,
                title_key = excluded.title_key,
                author_key = excluded.author_key
             RETURNING id",
        )
        .map_err(|e| AppError::Db(format!("prepare art upsert: {e}")))?;
    let mut link = tx
        .prepare("INSERT OR IGNORE INTO art_categories (art_id, category_id) VALUES (?1, ?2)")
        .map_err(|e| AppError::Db(format!("prepare seed link: {e}")))?;

    for art in arts {
        let mut linked: Vec<i64> = Vec::with_capacity(art.tags.len());
        let mut seen_slugs: HashSet<String> = HashSet::new();
        for tag in &art.tags {
            let slug = slugify(&tag.title);
            if slug.is_empty() || !seen_slugs.insert(slug.clone()) {
                continue;
            }
            let id = match category_ids.get(&slug) {
                Some(id) => *id,
                None => {
                    insert_category
                        .execute(rusqlite::params![slug, tag.title, tag.kind])
                        .map_err(|e| AppError::Db(format!("insert category {}: {e}", tag.title)))?;
                    let id: i64 = select_category
                        .query_row([&slug], |row| row.get(0))
                        .map_err(|e| AppError::Db(format!("id category {}: {e}", tag.title)))?;
                    category_ids.insert(slug.clone(), id);
                    id
                }
            };
            linked.push(id);
        }

        let source = format!("valoranttextart:{}", art.post_id);
        seen_sources.insert(source.clone());
        // One lookup classifies the row; the upsert itself returns the id, so
        // no second lookup is needed afterwards.
        let existed = select_art
            .query_row([&source], |row| row.get::<_, i64>(0))
            .optional()
            .map_err(|e| AppError::Db(format!("probe seed art {}: {e}", art.post_id)))?
            .is_some();

        let author = art.author.clone().unwrap_or_default();
        let id: i64 = upsert_art
            .query_row(
                rusqlite::params![
                    source,
                    art.title,
                    art.content,
                    art.author,
                    art.copies,
                    i64::from(art.nsfw),
                    art.created_at,
                    now,
                    super::model::text_key(&format!("{}\n{author}\n{}", art.title, art.content)),
                    super::model::text_key(&art.title),
                    super::model::text_key(&author),
                ],
                |row| row.get(0),
            )
            .map_err(|e| AppError::Db(format!("upsert seed art {}: {e}", art.post_id)))?;
        if existed {
            updated += 1;
        } else {
            inserted += 1;
        }

        linked.sort_unstable();
        linked.dedup();
        for category_id in linked {
            link.execute(rusqlite::params![id, category_id])
                .map_err(|e| AppError::Db(format!("link seed category: {e}")))?;
        }
    }

    // Withdraw work the source no longer publishes. The parser fails closed
    // on an empty page, so reaching this point means the listing was read in
    // full and the absence of a post id is real, not a partial fetch.
    let stale: Vec<i64> = {
        let mut stmt = tx
            .prepare("SELECT id, source FROM arts WHERE origin = 'seed'")
            .map_err(|e| AppError::Db(format!("prepare stale scan: {e}")))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| AppError::Db(format!("query stale scan: {e}")))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Db(format!("read stale scan: {e}")))?;
        rows.into_iter()
            .filter(|(_, source)| !seen_sources.contains(source))
            .map(|(id, _)| id)
            .collect()
    };
    for id in &stale {
        tx.execute("DELETE FROM arts WHERE id = ?1 AND origin = 'seed'", [id])
            .map_err(|e| AppError::Db(format!("withdraw stale art {id}: {e}")))?;
    }
    if !stale.is_empty() {
        tracing::info!(
            "withdrew {} seeded works absent from the source",
            stale.len()
        );
    }

    // Source categories nobody references any more; custom ones stay.
    tx.execute(
        "DELETE FROM categories
          WHERE kind != 'custom'
            AND NOT EXISTS (SELECT 1 FROM art_categories ac WHERE ac.category_id = categories.id)",
        [],
    )
    .map_err(|e| AppError::Db(format!("prune empty categories: {e}")))?;

    drop(insert_category);
    drop(select_category);
    drop(select_art);
    drop(upsert_art);
    drop(link);

    tx.commit()
        .map_err(|e| AppError::Db(format!("commit upsert_seed: {e}")))?;
    Ok((inserted, updated))
}

/// Create a user category. An existing slug is returned as is: the dictionary
/// does not grow synonym duplicates.
pub fn create_category(conn: &Connection, title: &str) -> Result<CategoryDto, AppError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("category name is empty".into()));
    }
    if title.chars().count() > MAX_CATEGORY_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "category name is longer than {MAX_CATEGORY_TITLE_CHARS} characters"
        )));
    }
    let slug = slugify(title);
    if slug.is_empty() {
        return Err(AppError::Validation(
            "category name contains no letters or digits".into(),
        ));
    }
    if let Some(existing) = read::category_by_slug(conn, &slug)? {
        return Ok(existing);
    }
    conn.execute(
        "INSERT INTO categories (slug, title, kind, sort) VALUES (?1, ?2, ?3, 0)",
        rusqlite::params![slug, title, CategoryKind::Custom],
    )
    .map_err(|e| AppError::Db(format!("insert category: {e}")))?;
    read::category_by_slug(conn, &slug)?
        .ok_or_else(|| AppError::Db("freshly created category not found".into()))
}

/// Normalize art text: trim each line's tail and drop empty edges.
/// Line breaks inside the art are significant and preserved as they are.
pub fn trim_art_content(raw: &str) -> String {
    let normalized = raw.replace('\r', "");
    let lines: Vec<&str> = normalized.lines().map(str::trim_end).collect();
    let first = lines.iter().position(|line| !line.trim().is_empty());
    let last = lines.iter().rposition(|line| !line.trim().is_empty());
    match (first, last) {
        (Some(first), Some(last)) => lines[first..=last].join("\n"),
        _ => String::new(),
    }
}

/// Category slug from a tag name: `Trash Talk` -> `trash-talk`.
/// Non-alphanumeric runs collapse into one dash; letters are lowercased.
pub fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut pending_dash = false;
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.extend(ch.to_lowercase());
        } else if !slug.is_empty() {
            pending_dash = true;
        }
    }
    slug
}

/// Edit a user work. Seeded rows are refused with `VALIDATION`: they are
/// refreshed from the source, so an edit would be silently lost.
pub fn update_art(conn: &Connection, id: i64, input: &UpdateArtInput) -> Result<(), AppError> {
    let origin: String = conn
        .query_row("SELECT origin FROM arts WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| AppError::Db(format!("probe art {id}: {e}")))?
        .ok_or_else(|| AppError::NotFound(format!("art {id} not found")))?;
    if origin != "local" {
        return Err(AppError::Validation(format!(
            "art {id} came from the source and cannot be edited"
        )));
    }

    let title = input.title.trim();
    let content = trim_art_content(&input.content);
    validate_art_text(title, &content)?;

    let requested: HashSet<i64> = input.category_ids.iter().copied().collect();
    let known = existing_category_ids(conn, &requested)?;
    let mut unknown: Vec<i64> = requested.difference(&known).copied().collect();
    if !unknown.is_empty() {
        unknown.sort_unstable();
        return Err(AppError::Validation(format!(
            "unknown categories: {unknown:?}"
        )));
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("update_art transaction: {e}")))?;
    tx.execute(
        "UPDATE arts
            SET title = ?1, content = ?2, nsfw = ?3, search_text = ?4, title_key = ?5
          WHERE id = ?6",
        rusqlite::params![
            title,
            content,
            i64::from(input.nsfw),
            super::model::text_key(&format!("{title}\n\n{content}")),
            super::model::text_key(title),
            id,
        ],
    )
    .map_err(|e| AppError::Db(format!("update art {id}: {e}")))?;

    tx.execute("DELETE FROM art_categories WHERE art_id = ?1", [id])
        .map_err(|e| AppError::Db(format!("clear links of {id}: {e}")))?;
    {
        let mut link = tx
            .prepare("INSERT OR IGNORE INTO art_categories (art_id, category_id) VALUES (?1, ?2)")
            .map_err(|e| AppError::Db(format!("prepare art link: {e}")))?;
        let mut ordered: Vec<i64> = requested.into_iter().collect();
        ordered.sort_unstable();
        for category_id in ordered {
            link.execute(rusqlite::params![id, category_id])
                .map_err(|e| AppError::Db(format!("link category {category_id}: {e}")))?;
        }
    }
    tx.commit()
        .map_err(|e| AppError::Db(format!("commit update_art: {e}")))?;
    Ok(())
}

/// Delete a user work. Seeded rows are refused for the same reason as edits;
/// they disappear on their own when the source stops publishing them.
pub fn delete_art(conn: &Connection, id: i64) -> Result<(), AppError> {
    let origin: String = conn
        .query_row("SELECT origin FROM arts WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| AppError::Db(format!("probe art {id}: {e}")))?
        .ok_or_else(|| AppError::NotFound(format!("art {id} not found")))?;
    if origin != "local" {
        return Err(AppError::Validation(format!(
            "art {id} came from the source and cannot be deleted"
        )));
    }
    conn.execute("DELETE FROM arts WHERE id = ?1", [id])
        .map_err(|e| AppError::Db(format!("delete art {id}: {e}")))?;
    Ok(())
}

/// Whether the same text is already in the collection, under any title.
/// The Add screen asks before saving, so a double paste is visible.
pub fn find_duplicate(conn: &Connection, content: &str) -> Result<Option<i64>, AppError> {
    let normalized = trim_art_content(content);
    if normalized.is_empty() {
        return Ok(None);
    }
    conn.query_row(
        "SELECT id FROM arts WHERE content = ?1 ORDER BY id LIMIT 1",
        [&normalized],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| AppError::Db(format!("duplicate probe: {e}")))
}

/// The whole collection as a portable document. Ids are not exported: a
/// category is identified by its slug and a seeded work by its `source`.
pub fn export_catalog(conn: &Connection) -> Result<CatalogExport, AppError> {
    let categories: Vec<ExportCategory> = read::categories(conn)?
        .into_iter()
        .map(|category| ExportCategory {
            slug: category.slug,
            title: category.title,
            kind: category.kind,
            sort: category.sort,
        })
        .collect();

    let mut stmt = conn
        .prepare(
            "SELECT id, source, title, content, author, copies, source_copies, favorite,
                    origin, nsfw, created_at, added_at
               FROM arts ORDER BY id",
        )
        .map_err(|e| AppError::Db(format!("prepare export: {e}")))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, i64>(7)? != 0,
                row.get::<_, super::model::ArtOrigin>(8)?,
                row.get::<_, i64>(9)? != 0,
                row.get::<_, Option<i64>>(10)?,
                row.get::<_, i64>(11)?,
            ))
        })
        .map_err(|e| AppError::Db(format!("query export: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read export: {e}")))?;

    let mut arts = Vec::with_capacity(rows.len());
    for (
        id,
        source,
        title,
        content,
        author,
        copies,
        source_copies,
        favorite,
        origin,
        nsfw,
        created_at,
        added_at,
    ) in rows
    {
        let category_slugs = read::categories_of(conn, id)?
            .into_iter()
            .map(|category| category.slug)
            .collect();
        arts.push(ExportArt {
            source,
            title,
            content,
            author,
            copies,
            source_copies,
            favorite,
            origin,
            nsfw,
            created_at,
            added_at,
            category_slugs,
        });
    }

    Ok(CatalogExport {
        format: EXPORT_FORMAT.to_string(),
        schema: super::schema::CURRENT_VERSION,
        exported_at: super::schema::now_seconds(),
        categories,
        arts,
    })
}

/// Marker written into every export and required on import.
pub const EXPORT_FORMAT: &str = "textdrop-catalog-1";
/// Upper bound on an imported document, so a hostile file cannot exhaust RAM.
pub const MAX_IMPORT_ARTS: usize = 50_000;

/// Merge an export into the current collection.
///
/// Seeded rows match by `source`, the user's own by exact title and content;
/// categories match by slug. Nothing is deleted: an import adds and refreshes,
/// it never removes work the file does not mention.
pub fn import_catalog(
    conn: &Connection,
    export: &CatalogExport,
) -> Result<ImportSummaryDto, AppError> {
    if export.format != EXPORT_FORMAT {
        return Err(AppError::Validation(format!(
            "not a TextDrop export: format {:?} is not {EXPORT_FORMAT}",
            export.format
        )));
    }
    if export.schema > super::schema::CURRENT_VERSION {
        return Err(AppError::Validation(format!(
            "export was written by a newer build (schema v{} > v{})",
            export.schema,
            super::schema::CURRENT_VERSION
        )));
    }
    if export.arts.len() > MAX_IMPORT_ARTS {
        return Err(AppError::Validation(format!(
            "export holds {} works, over the {MAX_IMPORT_ARTS} cap",
            export.arts.len()
        )));
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("import transaction: {e}")))?;
    let mut categories_added = 0i64;
    let mut arts_added = 0i64;
    let mut arts_updated = 0i64;

    for category in &export.categories {
        let title = category.title.trim();
        if category.slug.is_empty() || title.is_empty() {
            continue;
        }
        let existed: Option<i64> = tx
            .query_row(
                "SELECT id FROM categories WHERE slug = ?1",
                [&category.slug],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| AppError::Db(format!("import category probe: {e}")))?;
        if existed.is_none() {
            tx.execute(
                "INSERT INTO categories (slug, title, kind, sort) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![category.slug, title, category.kind, category.sort],
            )
            .map_err(|e| AppError::Db(format!("import category {}: {e}", category.slug)))?;
            categories_added += 1;
        }
    }

    for art in &export.arts {
        let title = art.title.trim();
        let content = trim_art_content(&art.content);
        if title.is_empty() || content.is_empty() {
            continue;
        }
        let title: String = title.chars().take(MAX_TITLE_CHARS).collect();
        let content: String = content.chars().take(MAX_CONTENT_CHARS).collect();
        let author = art.author.clone().unwrap_or_default();
        let keys = (
            super::model::text_key(&format!("{title}\n{author}\n{content}")),
            super::model::text_key(&title),
            super::model::text_key(&author),
        );

        let existing: Option<i64> = match (&art.source, art.origin) {
            (Some(source), super::model::ArtOrigin::Seed) => tx
                .query_row("SELECT id FROM arts WHERE source = ?1", [source], |row| {
                    row.get(0)
                })
                .optional()
                .map_err(|e| AppError::Db(format!("import source probe: {e}")))?,
            _ => tx
                .query_row(
                    "SELECT id FROM arts WHERE origin = 'local' AND title = ?1 AND content = ?2",
                    rusqlite::params![title, content],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| AppError::Db(format!("import local probe: {e}")))?,
        };

        let id: i64 = match existing {
            Some(id) => {
                // Local counters take the larger value: merging two machines
                // must not lose copies made on either of them.
                tx.execute(
                    "UPDATE arts
                        SET title = ?1, content = ?2, author = ?3, nsfw = ?4,
                            copies = MAX(copies, ?5), source_copies = MAX(source_copies, ?6),
                            favorite = MAX(favorite, ?7), search_text = ?8,
                            title_key = ?9, author_key = ?10
                      WHERE id = ?11",
                    rusqlite::params![
                        title,
                        content,
                        art.author,
                        i64::from(art.nsfw),
                        art.copies.max(0),
                        art.source_copies.max(0),
                        i64::from(art.favorite),
                        keys.0,
                        keys.1,
                        keys.2,
                        id,
                    ],
                )
                .map_err(|e| AppError::Db(format!("import update {id}: {e}")))?;
                arts_updated += 1;
                id
            }
            None => tx
                .query_row(
                    "INSERT INTO arts
                        (source, title, content, author, copies, source_copies, favorite,
                         nsfw, origin, created_at, added_at, search_text, title_key, author_key)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                     RETURNING id",
                    rusqlite::params![
                        art.source,
                        title,
                        content,
                        art.author,
                        art.copies.max(0),
                        art.source_copies.max(0),
                        i64::from(art.favorite),
                        i64::from(art.nsfw),
                        art.origin,
                        art.created_at,
                        art.added_at,
                        keys.0,
                        keys.1,
                        keys.2,
                    ],
                    |row| row.get(0),
                )
                .map_err(|e| AppError::Db(format!("import insert: {e}")))?,
        };
        if existing.is_none() {
            arts_added += 1;
        }

        for slug in &art.category_slugs {
            tx.execute(
                "INSERT OR IGNORE INTO art_categories (art_id, category_id)
                 SELECT ?1, id FROM categories WHERE slug = ?2",
                rusqlite::params![id, slug],
            )
            .map_err(|e| AppError::Db(format!("import link {slug}: {e}")))?;
        }
    }

    tx.commit()
        .map_err(|e| AppError::Db(format!("commit import: {e}")))?;
    Ok(ImportSummaryDto {
        arts_added,
        arts_updated,
        categories_added,
    })
}
