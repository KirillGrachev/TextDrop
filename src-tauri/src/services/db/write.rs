//! Запись в каталог: пользовательские работы, счётчики, сид-upsert.

use rusqlite::Connection;

use super::model::{AddArtInput, CategoryDto};
use super::read;
use super::schema::now_seconds;
use crate::error::AppError;
use crate::services::seed::SeedArt;

/// Пределы пользовательского ввода: защищаем базу от случайных мегабайт
/// (вставленный лог или бинарный мусор не должны становиться «артом»).
const MAX_TITLE_CHARS: usize = 120;
const MAX_CONTENT_CHARS: usize = 20_000;

/// Добавить пользовательскую работу: валидация, затем одна транзакция.
pub fn add_art(conn: &Connection, input: &AddArtInput) -> Result<i64, AppError> {
    let title = input.title.trim();
    let content = trim_art_content(&input.content);

    if title.is_empty() {
        return Err(AppError::Validation(
            "заголовок не может быть пустым".into(),
        ));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "заголовок длиннее {MAX_TITLE_CHARS} символов"
        )));
    }
    if content.is_empty() {
        return Err(AppError::Validation(
            "текст арта не может быть пустым".into(),
        ));
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(AppError::Validation(format!(
            "текст арта длиннее {MAX_CONTENT_CHARS} символов"
        )));
    }

    let unknown: Vec<i64> = input
        .category_ids
        .iter()
        .filter(|id| {
            // COUNT(*) = 0 означает отсутствие категории в словаре.
            matches!(
                conn.query_row(
                    "SELECT COUNT(*) FROM categories WHERE id = ?1",
                    [**id],
                    |row| row.get::<_, i64>(0)
                ),
                Ok(0)
            )
        })
        .copied()
        .collect();
    if !unknown.is_empty() {
        return Err(AppError::Validation(format!(
            "неизвестные категории: {:?}",
            unknown
        )));
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("транзакция add_art: {e}")))?;
    let now = now_seconds();
    let id: i64 = tx
        .query_row(
            "INSERT INTO arts (source, title, content, author, copies, nsfw, origin, created_at, added_at)
             VALUES (NULL, ?1, ?2, NULL, 0, ?3, 'local', ?4, ?4)
             RETURNING id",
            rusqlite::params![title, content, i64::from(input.nsfw), now],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Db(format!("insert art: {e}")))?;

    for category_id in &input.category_ids {
        tx.execute(
            "INSERT OR IGNORE INTO art_categories (art_id, category_id) VALUES (?1, ?2)",
            rusqlite::params![id, category_id],
        )
        .map_err(|e| AppError::Db(format!("link category {category_id}: {e}")))?;
    }
    tx.commit()
        .map_err(|e| AppError::Db(format!("коммит add_art: {e}")))?;
    Ok(id)
}

/// Инкремент счётчика копирований: вызывается UI после успешной записи в буфер.
pub fn increment_copies(conn: &Connection, id: i64) -> Result<(), AppError> {
    let changed = conn
        .execute("UPDATE arts SET copies = copies + 1 WHERE id = ?1", [id])
        .map_err(|e| AppError::Db(format!("increment copies {id}: {e}")))?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("арт {id} не найден")));
    }
    Ok(())
}

/// Upsert сид-работ по уникальному `source`: повторный прогон НЕ пропускает
/// существующие строки, а освежает их (контент/счётчики/автор) — это чинит
/// уже сидированные базы после исправлений парсера. Пользовательские работы
/// (source NULL) не затрагиваются никогда.
/// Возвращает (вставлено новых, обновлено существующих).
pub fn upsert_seed(conn: &Connection, arts: &[SeedArt]) -> Result<(i64, i64), AppError> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| AppError::Db(format!("транзакция upsert_seed: {e}")))?;
    let now = now_seconds();
    let mut inserted = 0i64;
    let mut updated = 0i64;

    for art in arts {
        // Категории источника создаются по мере встречи: сид идемпотентен
        // и не требует отдельного прохода по словарю тегов.
        let mut category_ids = Vec::with_capacity(art.tags.len());
        for tag in &art.tags {
            let slug = slugify(&tag.title);
            if slug.is_empty() {
                continue;
            }
            tx.execute(
                "INSERT OR IGNORE INTO categories (slug, title, kind, sort) VALUES (?1, ?2, ?3, 0)",
                rusqlite::params![slug, tag.title, tag.kind],
            )
            .map_err(|e| AppError::Db(format!("insert category {}: {e}", tag.title)))?;
            let id: i64 = tx
                .query_row("SELECT id FROM categories WHERE slug = ?1", [slug], |row| {
                    row.get(0)
                })
                .map_err(|e| AppError::Db(format!("id category {}: {e}", tag.title)))?;
            category_ids.push(id);
        }

        let source = format!("valoranttextart:{}", art.post_id);
        let existed: bool = matches!(
            tx.query_row(
                "SELECT COUNT(*) FROM arts WHERE source = ?1",
                [&source],
                |row| row.get::<_, i64>(0)
            ),
            Ok(count) if count > 0
        );
        tx.execute(
            "INSERT INTO arts
                (source, title, content, author, copies, nsfw, origin, created_at, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'seed', ?7, ?8)
             ON CONFLICT(source) DO UPDATE SET
                title = excluded.title,
                content = excluded.content,
                author = excluded.author,
                copies = excluded.copies,
                nsfw = excluded.nsfw,
                created_at = excluded.created_at",
            rusqlite::params![
                source,
                art.title,
                art.content,
                art.author,
                art.copies,
                i64::from(art.nsfw),
                art.created_at,
                now
            ],
        )
        .map_err(|e| AppError::Db(format!("upsert seed art {}: {e}", art.post_id)))?;
        if existed {
            updated += 1;
        } else {
            inserted += 1;
        }
        let id: i64 = tx
            .query_row("SELECT id FROM arts WHERE source = ?1", [source], |row| {
                row.get(0)
            })
            .map_err(|e| AppError::Db(format!("id seed art {}: {e}", art.post_id)))?;
        for category_id in category_ids {
            tx.execute(
                "INSERT OR IGNORE INTO art_categories (art_id, category_id) VALUES (?1, ?2)",
                rusqlite::params![id, category_id],
            )
            .map_err(|e| AppError::Db(format!("link seed category: {e}")))?;
        }
    }

    tx.commit()
        .map_err(|e| AppError::Db(format!("коммит upsert_seed: {e}")))?;
    Ok((inserted, updated))
}

/// Создать пользовательскую категорию: существующий слаг возвращаем как есть,
/// дублей-синонимов в словаре не заводим.
pub fn create_category(conn: &Connection, title: &str) -> Result<CategoryDto, AppError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("название категории пустое".into()));
    }
    if title.chars().count() > MAX_CATEGORY_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "название категории длиннее {MAX_CATEGORY_TITLE_CHARS} символов"
        )));
    }
    let slug = slugify(title);
    if slug.is_empty() {
        return Err(AppError::Validation(
            "название категории не содержит букв или цифр".into(),
        ));
    }
    if let Some(existing) = read::category_by_slug(conn, &slug)? {
        return Ok(existing);
    }
    conn.execute(
        "INSERT INTO categories (slug, title, kind, sort) VALUES (?1, ?2, 'custom', 0)",
        rusqlite::params![slug, title],
    )
    .map_err(|e| AppError::Db(format!("insert category: {e}")))?;
    read::category_by_slug(conn, &slug)?
        .ok_or_else(|| AppError::Db("созданная категория не найдена".into()))
}

/// Предел длины названия пользовательской категории.
const MAX_CATEGORY_TITLE_CHARS: usize = 40;

/// Нормализация текста арта: trim каждой строки и пустых краёв.
/// Переводы строк внутри арта значимы и сохраняются как есть.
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

/// Слаг категории из имени тега: `Trash Talk` -> `trash-talk`.
/// Не-буквенно-цифровые символы схлопываются в дефис, регистр нижний.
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
