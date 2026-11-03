//! Чтение каталога: категории, поиск, карточка, похожие работы.
//!
//! Поиск в v1 — LIKE по заголовку и контенту: каталог измеряется сотнями
//! строк, а FTS5 unicode61 всё равно не токенизирует корейские заголовки
//! источника (обоснование см. ARCHITECTURE §2).

use rusqlite::{Connection, OptionalExtension};

use super::model::{ArtDto, CategoryDto, SearchPageDto, SearchParamsDto};
use crate::error::AppError;

/// Все категории: чипы каталога и селекты экрана добавления.
pub fn categories(conn: &Connection) -> Result<Vec<CategoryDto>, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, slug, title, kind, sort FROM categories ORDER BY kind, sort, title")
        .map_err(|e| AppError::Db(format!("prepare categories: {e}")))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(CategoryDto {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                kind: row.get(3)?,
                sort: row.get(4)?,
            })
        })
        .map_err(|e| AppError::Db(format!("query categories: {e}")))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read categories: {e}")))
}

/// Страница выдачи каталога с фильтрами и сортировкой.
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
        where_sql.push_str(" AND (title LIKE ? ESCAPE '\\' OR content LIKE ? ESCAPE '\\')");
        let pattern = format!("%{}%", escape_like(query));
        args.push(Box::new(pattern.clone()));
        args.push(Box::new(pattern));
    }
    if let Some(category_id) = params.category_id {
        where_sql.push_str(
            " AND EXISTS (SELECT 1 FROM art_categories ac
                          WHERE ac.art_id = arts.id AND ac.category_id = ?)",
        );
        args.push(Box::new(category_id));
    }

    let order = match params.sort.as_deref() {
        Some("new") => "ORDER BY added_at DESC, id DESC",
        // По умолчанию и для "popular": сначала самые копируемые.
        _ => "ORDER BY copies DESC, added_at DESC, id DESC",
    };

    let limit = params.limit.unwrap_or(48).clamp(1, 200);
    let offset = params.offset.unwrap_or(0).max(0);

    let total: i64 = {
        let sql = format!("SELECT COUNT(*) FROM arts {where_sql}");
        let refs: Vec<&dyn rusqlite::types::ToSql> = args.iter().map(|a| a.as_ref()).collect();
        conn.query_row(&sql, refs.as_slice(), |row| row.get(0))
            .map_err(|e| AppError::Db(format!("count search: {e}")))?
    };

    let sql = format!("SELECT id FROM arts {where_sql} {order} LIMIT ? OFFSET ?");
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Db(format!("prepare search: {e}")))?;
    let mut page_args = args;
    page_args.push(Box::new(limit));
    page_args.push(Box::new(offset));
    let refs: Vec<&dyn rusqlite::types::ToSql> = page_args.iter().map(|a| a.as_ref()).collect();
    let ids: Vec<i64> = stmt
        .query_map(refs.as_slice(), |row| row.get(0))
        .map_err(|e| AppError::Db(format!("query search: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read search: {e}")))?;

    let items = ids
        .into_iter()
        .map(|id| get(conn, id))
        .collect::<Result<Vec<Option<ArtDto>>, _>>()?
        .into_iter()
        .flatten()
        .collect();

    Ok(SearchPageDto { items, total })
}

/// Полная карточка работы: `None`, если id исчез между запросами.
pub fn get(conn: &Connection, id: i64) -> Result<Option<ArtDto>, AppError> {
    let art = conn
        .query_row(
            "SELECT id, title, content, author, copies, nsfw, created_at, added_at
             FROM arts WHERE id = ?1",
            [id],
            |row| {
                Ok(ArtDto {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    content: row.get(2)?,
                    author: row.get(3)?,
                    copies: row.get(4)?,
                    nsfw: row.get::<_, i64>(5)? != 0,
                    created_at: row.get(6)?,
                    added_at: row.get(7)?,
                    categories: Vec::new(),
                })
            },
        )
        .optional()
        .map_err(|e| AppError::Db(format!("get art {id}: {e}")))?;

    match art {
        Some(mut art) => {
            art.categories = categories_of(conn, art.id)?;
            Ok(Some(art))
        }
        None => Ok(None),
    }
}

/// Категория по слагу: дедупликация словаря при сиде и создании пользователем.
pub fn category_by_slug(conn: &Connection, slug: &str) -> Result<Option<CategoryDto>, AppError> {
    conn.query_row(
        "SELECT id, slug, title, kind, sort FROM categories WHERE slug = ?1",
        [slug],
        |row| {
            Ok(CategoryDto {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                kind: row.get(3)?,
                sort: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(|e| AppError::Db(format!("category_by_slug {slug}: {e}")))
}

/// Категории работы: чипы карточки и экрана добавления.
pub fn categories_of(conn: &Connection, art_id: i64) -> Result<Vec<CategoryDto>, AppError> {
    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.slug, c.title, c.kind, c.sort
             FROM categories c JOIN art_categories ac ON ac.category_id = c.id
             WHERE ac.art_id = ?1 ORDER BY c.kind, c.title",
        )
        .map_err(|e| AppError::Db(format!("prepare categories_of: {e}")))?;
    let rows = stmt
        .query_map([art_id], |row| {
            Ok(CategoryDto {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                kind: row.get(3)?,
                sort: row.get(4)?,
            })
        })
        .map_err(|e| AppError::Db(format!("query categories_of: {e}")))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read categories_of: {e}")))
}

/// Похожие работы: пересечение категорий, ближе всего по числу совпадений.
pub fn similar(conn: &Connection, id: i64, limit: i64) -> Result<Vec<ArtDto>, AppError> {
    let limit = limit.clamp(1, 24);
    let mut stmt = conn
        .prepare(
            "SELECT a.id, COUNT(*) AS overlap
             FROM arts a JOIN art_categories ac ON ac.art_id = a.id
             WHERE a.id != ?1
               AND ac.category_id IN (SELECT category_id FROM art_categories WHERE art_id = ?1)
             GROUP BY a.id
             ORDER BY overlap DESC, a.copies DESC
             LIMIT ?2",
        )
        .map_err(|e| AppError::Db(format!("prepare similar: {e}")))?;
    let ids: Vec<i64> = stmt
        .query_map([id, limit], |row| row.get(0))
        .map_err(|e| AppError::Db(format!("query similar: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(format!("read similar: {e}")))?;

    ids.into_iter()
        .map(|similar_id| get(conn, similar_id))
        .collect::<Result<Vec<Option<ArtDto>>, _>>()
        .map(|items| items.into_iter().flatten().collect())
}

/// Сводка сид-наполнения: сколько работ пришло с источника и когда.
pub fn seed_stats(conn: &Connection) -> Result<(i64, Option<i64>), AppError> {
    conn.query_row(
        "SELECT COUNT(*), MIN(added_at) FROM arts WHERE origin = 'seed'",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .map_err(|e| AppError::Db(format!("seed stats: {e}")))
}

/// Экранирование спецсимволов LIKE: пользовательский `%` в поиске — литерал, а не маска.
fn escape_like(pattern: &str) -> String {
    pattern
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}
