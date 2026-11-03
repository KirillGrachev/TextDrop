//! Разбор страницы выдачи valoranttextart.com.
//!
//! Вёрстка карточки (снапшот 2026-11-03 в `tests/fixtures/`):
//! ```html
//! <div class="post-item-wrapper" data-terms="13,12" data-clicks="2239" data-date="...">
//!   <div class="art-card" data-copy-text="…" data-post-id="4632">
//!     <div class="art-title">…</div>
//!     <div class="art-meta-row"><span>KOREA, NSFW &nbsp;|&nbsp; BY автор</span></div>
//! ```
//! Тело арта живёт в атрибуте `data-copy-text` (сущности декодирует сам парсер).
//! Разбор мягкий: битая карточка пропускается с предупреждением, но ноль
//! карточек — ошибка [`AppError::SeedParse`]: молча пустой каталог хуже падения.

use std::collections::HashMap;

use scraper::{ElementRef, Html, Selector};

use super::{SeedArt, SeedTag};
use crate::error::AppError;
use crate::services::db::write;

/// Теги-типы арта; прочие теги источника — регионы (Korea, Brazil, …).
const TYPE_TAGS: &[&str] = &[
    "cartoon",
    "text",
    "nsfw",
    "trash talk",
    "wholesome",
    "duolingo",
];

/// Разобрать страницу выдачи в список сид-работ.
pub fn parse_browse(
    html: &str,
    tag_names: &HashMap<i64, String>,
) -> Result<Vec<SeedArt>, AppError> {
    let document = Html::parse_document(html);
    let sel_wrapper = selector(".post-item-wrapper");
    let mut arts: Vec<SeedArt> = Vec::new();

    for wrapper in document.select(&sel_wrapper) {
        match parse_card(&wrapper, tag_names) {
            Some(art) => {
                if arts.iter().any(|seen| seen.post_id == art.post_id) {
                    tracing::warn!("дубль post_id {} пропущен", art.post_id);
                } else {
                    arts.push(art);
                }
            }
            None => tracing::warn!("карточка источника пропущена: не хватает полей"),
        }
    }

    if arts.is_empty() {
        return Err(AppError::SeedParse(
            "на странице выдачи не найдено ни одной карточки .art-card".to_string(),
        ));
    }
    tracing::info!("разобрано карточек источника: {}", arts.len());
    Ok(arts)
}

/// Одна карточка: `None`, если отсутствуют обязательные поля или пуст контент.
fn parse_card(wrapper: &ElementRef, tag_names: &HashMap<i64, String>) -> Option<SeedArt> {
    let card = wrapper.select(&selector(".art-card")).next()?;
    let element = card.value();

    let post_id = element.attr("data-post-id")?.trim().parse::<i64>().ok()?;
    let content = write::trim_art_content(&decode_copy_text(element.attr("data-copy-text")?));
    if content.is_empty() {
        return None;
    }

    let title = card
        .select(&selector(".art-title"))
        .next()
        .map(|node| node.text().collect::<String>().trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| format!("Арт {post_id}"));

    // Мета-строка: «KOREA, NSFW&nbsp;|&nbsp;BY имя»: неразрывные пробелы
    // нормализуем, автор идёт после вертикальной черты с префиксом «BY».
    let author = card
        .select(&selector(".art-meta-row span"))
        .next()
        .map(|node| node.text().collect::<String>())
        .map(|meta| meta.replace('\u{a0}', " "))
        .and_then(|meta| {
            meta.split('|')
                .nth(1)
                .map(str::trim)
                .map(|tail| tail.strip_prefix("BY").unwrap_or(tail).trim().to_string())
        })
        .filter(|author| !author.is_empty());

    let copies = wrapper
        .value()
        .attr("data-clicks")
        .and_then(|raw| raw.trim().parse::<i64>().ok())
        .unwrap_or(0);
    let created_at = wrapper
        .value()
        .attr("data-date")
        .and_then(|raw| raw.trim().parse::<i64>().ok());

    let tags: Vec<SeedTag> = wrapper
        .value()
        .attr("data-terms")
        .unwrap_or_default()
        .split(',')
        .filter_map(|raw| raw.trim().parse::<i64>().ok())
        .filter_map(|id| tag_names.get(&id))
        .map(|name| SeedTag {
            kind: kind_of(name).to_string(),
            title: name.clone(),
        })
        .collect();
    let nsfw = tags
        .iter()
        .any(|tag| tag.title.eq_ignore_ascii_case("nsfw"));

    Some(SeedArt {
        post_id,
        title,
        content,
        author,
        copies,
        created_at,
        tags,
        nsfw,
    })
}

/// Природа тега: тип арта или регион.
fn kind_of(name: &str) -> &'static str {
    if TYPE_TAGS.contains(&name.to_lowercase().as_str()) {
        "type"
    } else {
        "region"
    }
}

/// Реконструкция переносов строк арта.
///
/// Источник публикует работы в атрибуте `data-copy-text` БЕЗ переносов:
/// строки разделены обычными пробелами (новости сайта теряют `\n` в атрибутах,
/// и собственный copy-скрипт сайта отдаёт ту же однострочную строку).
/// Блочная графика (█▒░─) не содержит пробелов ВНУТРИ строки, поэтому для неё
/// переносы восстанавливаются разбиением по пробелам. Арты-предложения
/// (слова с пробелами) не трогаем: эвристика по доле «блочных» строк отличает
/// графику от текста и зафиксирована тестами на фикстуре.
fn decode_copy_text(raw: &str) -> String {
    let candidates: Vec<&str> = raw.split(' ').collect();
    if candidates.len() < 2 {
        return raw.to_string();
    }
    let blockish = candidates
        .iter()
        .filter(|line| line.chars().any(is_block_char))
        .count();
    if blockish * 10 >= candidates.len() * 6 {
        candidates.join("\n")
    } else {
        raw.to_string()
    }
}

/// Символы блочной графики: рамки, половинки, брилли (Box Drawing / Block Elements / Braille).
fn is_block_char(ch: char) -> bool {
    matches!(ch, '\u{2500}'..='\u{259f}' | '\u{25a0}'..='\u{25ff}' | '\u{2800}'..='\u{28ff}')
}

/// Селекторы статичны: падение здесь означало бы опечатку в коде, а не в вёрстке.
fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|e| panic!("некорректный селектор {css}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Снапшот живой выдачи, снятый 2026-11-03: 105 карточек.
    const FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/vta_browse_snapshot.html"
    ));

    fn tag_names() -> HashMap<i64, String> {
        [
            (4, "20RR Delivery"),
            (9, "Brazil"),
            (5, "Cartoon"),
            (32, "Duolingo"),
            (11, "France"),
            (25, "India"),
            (27, "Indonesia"),
            (31, "Korea"),
            (7, "NSFW"),
            (13, "Philippines"),
            (6, "Russia"),
            (26, "Spanish"),
            (8, "Text"),
            (20, "Thailand"),
            (12, "Trash Talk"),
            (24, "Turkey"),
            (10, "Vietnam"),
            (30, "Wholesome"),
        ]
        .into_iter()
        .map(|(id, name)| (id, name.to_string()))
        .collect()
    }

    #[test]
    fn parses_all_cards_of_snapshot() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        assert_eq!(arts.len(), 105, "снапшот содержит 105 карточек");
        let unique: std::collections::HashSet<i64> = arts.iter().map(|art| art.post_id).collect();
        assert_eq!(unique.len(), arts.len(), "post_id уникальны");
    }

    #[test]
    fn known_card_fields_are_mapped() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        let card = arts.iter().find(|art| art.post_id == 4632).unwrap();
        assert_eq!(card.title, "시발");
        assert_eq!(card.copies, 1894);
        assert!(card.nsfw, "тег NSFW поднимает флаг работы");
        assert_eq!(card.author.as_deref(), Some("진우 정"));
        assert!(
            card.content.contains('▒'),
            "тело арта декодировано из атрибута"
        );
        let kinds: Vec<&str> = card.tags.iter().map(|tag| tag.kind.as_str()).collect();
        assert!(kinds.contains(&"region"), "Korea — регион");
        assert!(kinds.contains(&"type"), "NSFW — тип");
    }

    #[test]
    fn content_is_normalized() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        for art in &arts {
            assert!(!art.content.is_empty());
            assert!(
                !art.content.lines().any(|line| line != line.trim_end()),
                "строки арта {} без хвостовых пробелов",
                art.post_id
            );
            assert!(!art.content.starts_with('\n') && !art.content.ends_with('\n'));
        }
    }

    #[test]
    fn line_breaks_are_reconstructed_for_block_arts() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        let cases = [(3790, 11), (2409, 13), (1489, 12)];
        for (post_id, lines) in cases {
            let art = arts.iter().find(|art| art.post_id == post_id).unwrap();
            assert_eq!(
                art.content.lines().count(),
                lines,
                "арт {post_id} восстановлен построчно"
            );
            assert!(
                !art.content.lines().any(|line| line.is_empty()),
                "арт {post_id} без пустых строк внутри"
            );
        }
    }

    #[test]
    fn sentence_arts_keep_their_spaces() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        let sentence = arts
            .iter()
            .find(|art| art.content.starts_with("Good game"))
            .expect("в фикстуре есть арт-предложение");
        assert_eq!(sentence.content.lines().count(), 1);
        assert!(sentence.content.contains(' '));
    }

    #[test]
    fn empty_page_is_parse_error_not_silent_zero() {
        let error = parse_browse("<html><body></body></html>", &tag_names()).unwrap_err();
        assert!(matches!(error, AppError::SeedParse(_)));
    }
}
