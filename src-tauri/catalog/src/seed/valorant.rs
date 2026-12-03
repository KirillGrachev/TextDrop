//! Parser for the valoranttextart.com browse page.
//!
//! Card layout (snapshot of 2026-11-03 in `tests/fixtures/`):
//! ```html
//! <div class="post-item-wrapper" data-terms="13,12" data-clicks="2239" data-date="...">
//!   <div class="art-card" data-copy-text="…" data-post-id="4632">
//!     <div class="art-title">…</div>
//!     <div class="art-meta-row"><span>KOREA, NSFW &nbsp;|&nbsp; BY author</span></div>
//! ```
//! The art body lives in the `data-copy-text` attribute (the HTML parser
//! decodes entities). Parsing is lenient: a broken card is skipped with a
//! warning, but zero cards is an [`AppError::SeedParse`] — a silently empty
//! catalog is worse than a visible failure.
//!
//! Selectors are compiled once into `OnceLock` statics. They used to be
//! re-parsed for every card, which meant five CSS parses per card on a page of
//! ~105 cards.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use scraper::{ElementRef, Html, Selector};

use super::model::{SeedArt, SeedTag};
use crate::db::model::CategoryKind;
use crate::db::write;
use crate::error::AppError;

/// Art-type tags; every other source tag is a region (Korea, Brazil, …).
const TYPE_TAGS: &[&str] = &[
    "cartoon",
    "text",
    "nsfw",
    "trash talk",
    "wholesome",
    "duolingo",
];

/// Per-card limits. The page is remote input: one malformed card must not be
/// able to put a multi-megabyte blob into the local database.
const MAX_CONTENT_CHARS: usize = 20_000;
/// Same limit as the Add form: one rule for a seeded and a user title.
const MAX_TITLE_CHARS: usize = write::MAX_TITLE_CHARS;
/// Upper bound on cards accepted from a single page.
const MAX_CARDS: usize = 5_000;

/// Parse the browse page into seed works.
pub fn parse_browse(
    html: &str,
    tag_names: &HashMap<i64, String>,
) -> Result<Vec<SeedArt>, AppError> {
    let document = Html::parse_document(html);
    let mut arts: Vec<SeedArt> = Vec::new();
    // Membership test instead of a linear scan per card: the old duplicate
    // check made parsing quadratic in the number of cards.
    let mut seen: HashSet<i64> = HashSet::new();

    for wrapper in document.select(wrapper_selector()) {
        if arts.len() >= MAX_CARDS {
            tracing::warn!("source page exceeded {MAX_CARDS} cards, truncating");
            break;
        }
        match parse_card(&wrapper, tag_names) {
            Some(art) => {
                if seen.insert(art.post_id) {
                    arts.push(art);
                } else {
                    tracing::warn!("duplicate post_id {} skipped", art.post_id);
                }
            }
            None => tracing::warn!("source card skipped: required fields missing"),
        }
    }

    if arts.is_empty() {
        return Err(AppError::SeedParse(
            "no .art-card found on the browse page".to_string(),
        ));
    }
    tracing::info!("parsed {} source cards", arts.len());
    Ok(arts)
}

/// One card, or `None` when required fields are missing or the body is empty.
fn parse_card(wrapper: &ElementRef, tag_names: &HashMap<i64, String>) -> Option<SeedArt> {
    let card = wrapper.select(card_selector()).next()?;
    let element = card.value();

    let post_id = element.attr("data-post-id")?.trim().parse::<i64>().ok()?;
    let content = write::trim_art_content(&decode_copy_text(element.attr("data-copy-text")?));
    if content.is_empty() {
        return None;
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        tracing::warn!("source card {post_id} skipped: body exceeds {MAX_CONTENT_CHARS} chars");
        return None;
    }

    let title = card
        .select(title_selector())
        .next()
        .map(|node| node.text().collect::<String>().trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| format!("Art {post_id}"));
    let title: String = title.chars().take(MAX_TITLE_CHARS).collect();

    // Meta row: "KOREA, NSFW&nbsp;|&nbsp;BY name". Non-breaking spaces are
    // normalized; the author follows the vertical bar with a "BY" prefix.
    let author = card
        .select(meta_selector())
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
        .unwrap_or(0)
        .max(0);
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
            kind: kind_of(name),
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

/// Whether a tag names an art type or a region.
fn kind_of(name: &str) -> CategoryKind {
    if TYPE_TAGS.contains(&name.to_lowercase().as_str()) {
        CategoryKind::Type
    } else {
        CategoryKind::Region
    }
}

/// Reconstruct the art's line breaks.
///
/// The source publishes works in `data-copy-text` WITHOUT line breaks: lines
/// are separated by plain spaces (the site loses `\n` in attributes, and its
/// own copy script emits the same single-line string). Block graphics
/// (█▒░─) contain no spaces INSIDE a line, so for those the breaks are
/// restored by splitting on spaces. Sentence arts (words with spaces) are
/// left alone: a heuristic on the share of "block" lines separates graphics
/// from text and is pinned by tests on the fixture.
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

/// Block-graphics characters: box drawing, block elements, braille.
fn is_block_char(ch: char) -> bool {
    matches!(ch, '\u{2500}'..='\u{259f}' | '\u{25a0}'..='\u{25ff}' | '\u{2800}'..='\u{28ff}')
}

/// A static selector. A failure here is a typo in this file, not a change in
/// the remote layout, so it panics loudly at first use instead of degrading.
fn static_selector(css: &'static str) -> Selector {
    Selector::parse(css).unwrap_or_else(|e| panic!("invalid static selector {css}: {e}"))
}

fn wrapper_selector() -> &'static Selector {
    SELECTOR_WRAPPER.get_or_init(|| static_selector(".post-item-wrapper"))
}

fn card_selector() -> &'static Selector {
    SELECTOR_CARD.get_or_init(|| static_selector(".art-card"))
}

fn title_selector() -> &'static Selector {
    SELECTOR_TITLE.get_or_init(|| static_selector(".art-title"))
}

fn meta_selector() -> &'static Selector {
    SELECTOR_META.get_or_init(|| static_selector(".art-meta-row span"))
}

static SELECTOR_WRAPPER: OnceLock<Selector> = OnceLock::new();
static SELECTOR_CARD: OnceLock<Selector> = OnceLock::new();
static SELECTOR_TITLE: OnceLock<Selector> = OnceLock::new();
static SELECTOR_META: OnceLock<Selector> = OnceLock::new();

#[cfg(test)]
mod tests {
    use super::*;

    /// Snapshot of the live browse page taken 2026-11-03: 105 cards.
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
        assert_eq!(arts.len(), 105, "the snapshot holds 105 cards");
        let unique: HashSet<i64> = arts.iter().map(|art| art.post_id).collect();
        assert_eq!(unique.len(), arts.len(), "post_id values are unique");
    }

    #[test]
    fn known_card_fields_are_mapped() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        let card = arts.iter().find(|art| art.post_id == 4632).unwrap();
        assert_eq!(card.title, "시발");
        assert_eq!(card.copies, 1894);
        assert!(card.nsfw, "the NSFW tag raises the work's flag");
        assert_eq!(card.author.as_deref(), Some("진우 정"));
        assert!(
            card.content.contains('▒'),
            "the body is decoded from the attribute"
        );
        let kinds: Vec<CategoryKind> = card.tags.iter().map(|tag| tag.kind).collect();
        assert!(kinds.contains(&CategoryKind::Region), "Korea is a region");
        assert!(kinds.contains(&CategoryKind::Type), "NSFW is a type");
    }

    #[test]
    fn content_is_normalized() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        for art in &arts {
            assert!(!art.content.is_empty());
            assert!(
                !art.content.lines().any(|line| line != line.trim_end()),
                "art {} has no trailing whitespace on any line",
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
                "art {post_id} is restored line by line"
            );
            assert!(
                !art.content.lines().any(|line| line.is_empty()),
                "art {post_id} has no empty inner lines"
            );
        }
    }

    #[test]
    fn sentence_arts_keep_their_spaces() {
        let arts = parse_browse(FIXTURE, &tag_names()).unwrap();
        let sentence = arts
            .iter()
            .find(|art| art.content.starts_with("Good game"))
            .expect("the fixture contains a sentence art");
        assert_eq!(sentence.content.lines().count(), 1);
        assert!(sentence.content.contains(' '));
    }

    #[test]
    fn empty_page_is_parse_error_not_silent_zero() {
        let error = parse_browse("<html><body></body></html>", &tag_names()).unwrap_err();
        assert!(matches!(error, AppError::SeedParse(_)));
    }

    #[test]
    fn duplicate_post_ids_collapse_to_one_work() {
        let card = r#"<div class="post-item-wrapper" data-terms="7" data-clicks="5">
            <div class="art-card" data-post-id="1" data-copy-text="█▒ █▒">
              <div class="art-title">dup</div>
            </div></div>"#;
        let html = format!("<html><body>{card}{card}</body></html>");
        let arts = parse_browse(&html, &tag_names()).unwrap();
        assert_eq!(arts.len(), 1);
    }

    #[test]
    fn oversized_body_is_rejected() {
        let body = "█".repeat(MAX_CONTENT_CHARS + 1);
        let html = format!(
            r#"<html><body><div class="post-item-wrapper">
               <div class="art-card" data-post-id="9" data-copy-text="{body}"></div>
               </div></body></html>"#
        );
        let error = parse_browse(&html, &tag_names()).unwrap_err();
        assert!(matches!(error, AppError::SeedParse(_)));
    }

    #[test]
    fn negative_click_counter_is_clamped() {
        let html = r#"<html><body><div class="post-item-wrapper" data-clicks="-42">
            <div class="art-card" data-post-id="3" data-copy-text="█▒ █▒"></div>
            </div></body></html>"#;
        let arts = parse_browse(html, &tag_names()).unwrap();
        assert_eq!(arts[0].copies, 0);
    }
}
