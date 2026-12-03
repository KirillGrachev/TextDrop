//! Storage-layer tests: migrations, seed upsert, search filters, validation.

use super::model::{AddArtInput, CategoryKind, SearchParamsDto, SortOrder};
use super::{read, write, Catalog};
use crate::error::AppError;
use crate::seed::model::{SeedArt, SeedTag};

fn seed_arts() -> Vec<SeedArt> {
    vec![
        SeedArt {
            post_id: 1,
            title: "Cat".to_string(),
            content: "/\\_/\\\n( o.o )".to_string(),
            author: Some("Author".to_string()),
            copies: 42,
            created_at: Some(1_700_000_000),
            tags: vec![
                SeedTag {
                    title: "Cartoon".to_string(),
                    kind: CategoryKind::Type,
                },
                SeedTag {
                    title: "Korea".to_string(),
                    kind: CategoryKind::Region,
                },
            ],
            nsfw: false,
        },
        SeedArt {
            post_id: 2,
            title: "Trash talk".to_string(),
            content: "█▓▒░".to_string(),
            author: None,
            copies: 7,
            created_at: None,
            tags: vec![SeedTag {
                title: "NSFW".to_string(),
                kind: CategoryKind::Type,
            }],
            nsfw: true,
        },
    ]
}

fn category_id(catalog: &Catalog, slug: &str) -> i64 {
    catalog
        .with_conn(|conn| {
            Ok(read::categories(conn)?
                .into_iter()
                .find(|c| c.slug == slug)
                .expect("category exists")
                .id)
        })
        .unwrap()
}

#[test]
fn migration_sets_version_one() {
    let catalog = Catalog::open_in_memory().unwrap();
    let version = catalog.with_conn(super::schema::current_version).unwrap();
    assert_eq!(version, 1);
}

#[test]
fn seed_upsert_is_idempotent_and_keeps_user_arts() {
    let catalog = Catalog::open_in_memory().unwrap();
    let arts = seed_arts();

    let counts = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!(counts, (2, 0));

    // A user work has no source and takes no part in the upsert.
    catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Mine".to_string(),
                    content: "(^_^)".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    let counts = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!(counts, (0, 2));

    let page = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    include_nsfw: Some(true),
                    limit: Some(100),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(page.total, 3);
}

#[test]
fn search_hides_nsfw_by_default_and_filters_by_category_and_query() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();

    let safe = catalog
        .with_conn(|conn| read::search(conn, &SearchParamsDto::default()))
        .unwrap();
    assert_eq!(
        safe.total, 1,
        "without include_nsfw the page is strictly safe"
    );

    let with_nsfw = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    include_nsfw: Some(true),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(with_nsfw.total, 2);

    let cartoon_id = category_id(&catalog, "cartoon");
    let cartoon = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    category_id: Some(cartoon_id),
                    include_nsfw: Some(true),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(cartoon.total, 1);
    assert_eq!(cartoon.items[0].title, "Cat");

    let by_query = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    query: Some("o.o".to_string()),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(by_query.total, 1, "LIKE searches the art body too");
}

#[test]
fn similar_returns_arts_sharing_categories() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();
    let cartoon_id = category_id(&catalog, "cartoon");
    let third = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Another cat".to_string(),
                    content: "=^..^=".to_string(),
                    category_ids: vec![cartoon_id],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    let similar = catalog.with_conn(|conn| read::similar(conn, 1, 4)).unwrap();
    assert_eq!(similar.len(), 1);
    assert_eq!(similar[0].id, third);
}

#[test]
fn add_art_rejects_empty_and_overlong_input() {
    let catalog = Catalog::open_in_memory().unwrap();
    let empty = catalog.with_conn(|conn| {
        write::add_art(
            conn,
            &AddArtInput {
                title: "   ".to_string(),
                content: "  \n  ".to_string(),
                category_ids: vec![],
                nsfw: false,
            },
        )
    });
    assert!(matches!(empty, Err(AppError::Validation(_))));

    let overlong = catalog.with_conn(|conn| {
        write::add_art(
            conn,
            &AddArtInput {
                title: "ok".to_string(),
                content: "x".repeat(20_001),
                category_ids: vec![],
                nsfw: false,
            },
        )
    });
    assert!(matches!(overlong, Err(AppError::Validation(_))));

    let unknown_category = catalog.with_conn(|conn| {
        write::add_art(
            conn,
            &AddArtInput {
                title: "ok".to_string(),
                content: "(^_^)".to_string(),
                category_ids: vec![999],
                nsfw: false,
            },
        )
    });
    assert!(matches!(unknown_category, Err(AppError::Validation(_))));
}

#[test]
fn increment_copies_reports_missing_art() {
    let catalog = Catalog::open_in_memory().unwrap();
    let result = catalog.with_conn(|conn| write::increment_copies(conn, 777));
    assert!(matches!(result, Err(AppError::NotFound(_))));
}

#[test]
fn rerun_repairs_stored_seed_content() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();

    // The source "fixed" the content: a repeat seed updates the row instead of
    // creating a duplicate.
    let mut repaired = seed_arts();
    repaired[0].content = "/\\_/\\\n( o.o )\n > ^ <".to_string();
    let counts = catalog
        .with_conn(|conn| write::upsert_seed(conn, &repaired))
        .unwrap();
    assert_eq!(counts, (0, 2));

    let page = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    query: Some("> ^ <".to_string()),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(page.total, 1, "refreshed content is searchable");
}

#[test]
fn create_category_dedups_by_slug_and_validates() {
    let catalog = Catalog::open_in_memory().unwrap();
    let created = catalog
        .with_conn(|conn| write::create_category(conn, "My cats"))
        .unwrap();
    assert_eq!(created.kind, CategoryKind::Custom);

    let same = catalog
        .with_conn(|conn| write::create_category(conn, "my-cats!"))
        .unwrap();
    assert_eq!(
        same.id, created.id,
        "the same slug does not create a duplicate"
    );

    let empty = catalog.with_conn(|conn| write::create_category(conn, "   "));
    assert!(matches!(empty, Err(AppError::Validation(_))));
}

#[test]
fn slugify_collapses_symbols_and_lowercases() {
    assert_eq!(write::slugify("Trash Talk"), "trash-talk");
    assert_eq!(write::slugify("  20RR   Delivery! "), "20rr-delivery");
    assert_eq!(write::slugify("한국"), "한국");
    assert_eq!(write::slugify("!!!"), "");
}

/// Regression: a page used to be assembled with one `get` plus one
/// `categories_of` per row. Batching must still attach the right categories to
/// every item, including works with none.
#[test]
fn every_page_item_carries_its_own_categories() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();
    let bare = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "No tags".to_string(),
                    content: "(^_^)".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    let page = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    include_nsfw: Some(true),
                    limit: Some(100),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(page.items.len(), 3);
    for item in &page.items {
        let expected = catalog
            .with_conn(|conn| read::categories_of(conn, item.id))
            .unwrap();
        assert_eq!(item.categories, expected, "art {} categories", item.id);
    }
    let bare_item = page.items.iter().find(|item| item.id == bare).unwrap();
    assert!(bare_item.categories.is_empty());
}

/// Regression: `offset` existed in the contract but no screen used it, and the
/// ordering had no unique tiebreaker, so pages could overlap.
#[test]
fn pagination_covers_every_row_exactly_once() {
    let catalog = Catalog::open_in_memory().unwrap();
    let arts: Vec<SeedArt> = (1..=25)
        .map(|id| SeedArt {
            post_id: id,
            title: format!("Art {id}"),
            content: format!("body {id}"),
            author: None,
            // Identical counters force the tiebreaker path.
            copies: 5,
            created_at: None,
            tags: vec![],
            nsfw: false,
        })
        .collect();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();

    let mut seen: Vec<i64> = Vec::new();
    for offset in [0, 10, 20] {
        let page = catalog
            .with_conn(|conn| {
                read::search(
                    conn,
                    &SearchParamsDto {
                        sort: Some(SortOrder::Popular),
                        limit: Some(10),
                        offset: Some(offset),
                        ..Default::default()
                    },
                )
            })
            .unwrap();
        assert_eq!(page.total, 25);
        seen.extend(page.items.iter().map(|item| item.id));
    }
    assert_eq!(seen.len(), 25);
    let unique: std::collections::HashSet<i64> = seen.iter().copied().collect();
    assert_eq!(unique.len(), 25, "pages must not overlap or skip rows");
}

#[test]
fn like_wildcards_in_the_query_are_literal() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();
    catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "100% sure".to_string(),
                    content: "a_b".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    // "_" occurs both in the added body `a_b` and in the seeded cat `/\_/\`.
    for (query, expected) in [("100%", 1), ("a_b", 1), ("%", 1), ("_", 2)] {
        let page = catalog
            .with_conn(|conn| {
                read::search(
                    conn,
                    &SearchParamsDto {
                        query: Some(query.to_string()),
                        ..Default::default()
                    },
                )
            })
            .unwrap();
        assert_eq!(page.total, expected, "query {query:?} is a literal");
    }
}

#[test]
fn duplicate_category_ids_are_accepted_and_linked_once() {
    let catalog = Catalog::open_in_memory().unwrap();
    let id = catalog
        .with_conn(|conn| write::create_category(conn, "Cats"))
        .unwrap()
        .id;
    let art = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Cat".to_string(),
                    content: "=^..^=".to_string(),
                    category_ids: vec![id, id, id],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    let categories = catalog
        .with_conn(|conn| read::categories_of(conn, art))
        .unwrap();
    assert_eq!(categories.len(), 1);
}

#[test]
fn unknown_category_report_is_sorted_and_deduplicated() {
    let catalog = Catalog::open_in_memory().unwrap();
    let error = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Cat".to_string(),
                    content: "=^..^=".to_string(),
                    category_ids: vec![9, 4, 9],
                    nsfw: false,
                },
            )
        })
        .unwrap_err();
    match error {
        AppError::Validation(message) => assert!(message.contains("[4, 9]"), "{message}"),
        other => panic!("expected validation error, got {other:?}"),
    }
}

#[test]
fn similar_keeps_the_overlap_ranking() {
    let catalog = Catalog::open_in_memory().unwrap();
    let cats = catalog
        .with_conn(|conn| write::create_category(conn, "Cats"))
        .unwrap()
        .id;
    let korea = catalog
        .with_conn(|conn| write::create_category(conn, "Korea"))
        .unwrap()
        .id;
    let mut ids = Vec::new();
    for (title, categories) in [
        ("target", vec![cats, korea]),
        ("one overlap", vec![cats]),
        ("two overlaps", vec![cats, korea]),
    ] {
        ids.push(
            catalog
                .with_conn(|conn| {
                    write::add_art(
                        conn,
                        &AddArtInput {
                            title: title.to_string(),
                            content: "(^_^)".to_string(),
                            category_ids: categories,
                            nsfw: false,
                        },
                    )
                })
                .unwrap(),
        );
    }
    let similar = catalog
        .with_conn(|conn| read::similar(conn, ids[0], 4))
        .unwrap();
    assert_eq!(similar.len(), 2);
    assert_eq!(similar[0].id, ids[2], "two shared categories rank first");
    assert_eq!(similar[1].id, ids[1]);
}

#[test]
fn deleting_an_art_cascades_its_category_links() {
    let catalog = Catalog::open_in_memory().unwrap();
    let id = catalog
        .with_conn(|conn| write::create_category(conn, "Cats"))
        .unwrap()
        .id;
    let art = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Cat".to_string(),
                    content: "=^..^=".to_string(),
                    category_ids: vec![id],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    let left = catalog
        .with_conn(|conn| {
            conn.execute("DELETE FROM arts WHERE id = ?1", [art])
                .map_err(AppError::from)?;
            conn.query_row("SELECT COUNT(*) FROM art_categories", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(left, 0, "foreign_keys pragma must be active");
}

#[test]
fn busy_timeout_is_configured_on_every_connection() {
    let catalog = Catalog::open_in_memory().unwrap();
    let millis = catalog
        .with_conn(|conn| {
            conn.query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(millis, 5_000);
}

#[test]
fn empty_category_and_id_sets_are_no_ops() {
    let catalog = Catalog::open_in_memory().unwrap();
    let categories = catalog
        .with_conn(|conn| read::categories_of(conn, 1))
        .unwrap();
    assert!(categories.is_empty());
    let similar = catalog.with_conn(|conn| read::similar(conn, 1, 4)).unwrap();
    assert!(similar.is_empty());
}
