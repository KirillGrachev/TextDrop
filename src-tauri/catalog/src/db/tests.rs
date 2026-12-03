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
fn migration_reaches_the_current_version() {
    let catalog = Catalog::open_in_memory().unwrap();
    let version = catalog.with_conn(super::schema::current_version).unwrap();
    assert_eq!(version, super::schema::CURRENT_VERSION);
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

/// A seeded work with a Russian title, for the case-folding regressions.
fn russian_seed(post_id: i64, title: &str, author: &str) -> SeedArt {
    SeedArt {
        post_id,
        title: title.to_string(),
        content: "(=^..^=)".to_string(),
        author: Some(author.to_string()),
        copies: 5,
        created_at: None,
        tags: vec![SeedTag {
            title: "Text".to_string(),
            kind: CategoryKind::Type,
        }],
        nsfw: false,
    }
}

fn search_titles(catalog: &Catalog, params: SearchParamsDto) -> Vec<String> {
    catalog
        .with_conn(|conn| Ok(read::search(conn, &params)?.items))
        .unwrap()
        .into_iter()
        .map(|art| art.title)
        .collect()
}

/// Regression: SQLite `LIKE` folds ASCII only, so `кот` never matched `Кот`.
#[test]
fn search_folds_unicode_case_and_yo() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| {
            write::upsert_seed(
                conn,
                &[
                    russian_seed(10, "Кот", "Автор"),
                    russian_seed(11, "Ёжик", "Другой"),
                ],
            )
        })
        .unwrap();

    for query in ["кот", "КОТ", "Кот"] {
        let params = SearchParamsDto {
            query: Some(query.to_string()),
            ..Default::default()
        };
        assert_eq!(
            search_titles(&catalog, params),
            vec!["Кот"],
            "query {query}"
        );
    }

    let params = SearchParamsDto {
        query: Some("ежик".to_string()),
        ..Default::default()
    };
    assert_eq!(search_titles(&catalog, params), vec!["Ёжик"]);
}

#[test]
fn search_matches_the_author_and_filters_by_it() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| {
            write::upsert_seed(
                conn,
                &[
                    russian_seed(10, "Кот", "Мурлыка"),
                    russian_seed(11, "Пёс", "Другой"),
                ],
            )
        })
        .unwrap();

    let by_query = SearchParamsDto {
        query: Some("мурлыка".to_string()),
        ..Default::default()
    };
    assert_eq!(search_titles(&catalog, by_query), vec!["Кот"]);

    let by_author = SearchParamsDto {
        author: Some("другой".to_string()),
        ..Default::default()
    };
    assert_eq!(search_titles(&catalog, by_author), vec!["Пёс"]);
}

#[test]
fn title_sort_orders_by_the_folded_title() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| {
            write::upsert_seed(
                conn,
                &[
                    russian_seed(1, "яблоко", "a"),
                    russian_seed(2, "Абрикос", "a"),
                    russian_seed(3, "Банан", "a"),
                ],
            )
        })
        .unwrap();

    let params = SearchParamsDto {
        sort: Some(SortOrder::Title),
        ..Default::default()
    };
    assert_eq!(
        search_titles(&catalog, params),
        vec!["Абрикос", "Банан", "яблоко"]
    );
}

/// Regression: a refresh used to overwrite `copies` with the source number,
/// destroying the count of copies made in this installation.
#[test]
fn refresh_keeps_local_copies_and_favourites() {
    let catalog = Catalog::open_in_memory().unwrap();
    let arts = vec![russian_seed(10, "Кот", "Автор")];
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();

    let id = catalog
        .with_conn(|conn| Ok(read::search(conn, &SearchParamsDto::default())?.items[0].id))
        .unwrap();
    catalog
        .with_conn(|conn| {
            write::increment_copies(conn, id)?;
            write::increment_copies(conn, id)?;
            write::set_favorite(conn, id, true)
        })
        .unwrap();

    let mut refreshed = arts.clone();
    refreshed[0].copies = 9_999;
    refreshed[0].content = "(=^.-^=)".to_string();
    let counts = catalog
        .with_conn(|conn| write::upsert_seed(conn, &refreshed))
        .unwrap();
    assert_eq!(counts, (0, 1));

    let art = catalog
        .with_conn(|conn| read::get(conn, id))
        .unwrap()
        .expect("art survives the refresh");
    assert_eq!(art.copies, 2, "local counter is untouched");
    assert_eq!(art.source_copies, 9_999, "published counter is refreshed");
    assert!(art.favorite, "the favourite mark survives");
    assert_eq!(art.content, "(=^.-^=)");
}

#[test]
fn popularity_uses_both_counters() {
    let catalog = Catalog::open_in_memory().unwrap();
    let mut arts = vec![
        russian_seed(1, "Source hit", "a"),
        russian_seed(2, "Local hit", "a"),
    ];
    arts[0].copies = 100;
    arts[1].copies = 1;
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();

    let local_id = catalog
        .with_conn(|conn| {
            Ok(read::search(
                conn,
                &SearchParamsDto {
                    query: Some("Local hit".into()),
                    ..Default::default()
                },
            )?
            .items[0]
                .id)
        })
        .unwrap();
    catalog
        .with_conn(|conn| {
            for _ in 0..200 {
                write::increment_copies(conn, local_id)?;
            }
            Ok(())
        })
        .unwrap();

    assert_eq!(
        search_titles(&catalog, SearchParamsDto::default()),
        vec!["Local hit", "Source hit"]
    );
}

#[test]
fn refresh_withdraws_work_absent_from_the_source_and_prunes_categories() {
    let catalog = Catalog::open_in_memory().unwrap();
    let mut arts = seed_arts();
    arts.push(russian_seed(3, "Своё", "Автор"));
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();

    // The user's own work and a custom category must survive any refresh.
    let custom = catalog
        .with_conn(|conn| write::create_category(conn, "My own"))
        .unwrap();
    let own = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Mine".to_string(),
                    content: "^_^".to_string(),
                    category_ids: vec![custom.id],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    // The source now publishes only post 1.
    let shrunk = vec![arts[0].clone()];
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &shrunk))
        .unwrap();

    let titles = search_titles(
        &catalog,
        SearchParamsDto {
            include_nsfw: Some(true),
            ..Default::default()
        },
    );
    // Popular order: the seeded work carries the published counter.
    assert_eq!(titles, vec!["Cat", "Mine"]);
    assert!(catalog
        .with_conn(|conn| read::get(conn, own))
        .unwrap()
        .is_some());

    let slugs: Vec<String> = catalog
        .with_conn(read::categories)
        .unwrap()
        .into_iter()
        .map(|category| category.slug)
        .collect();
    assert!(
        slugs.contains(&"my-own".to_string()),
        "custom kept: {slugs:?}"
    );
    assert!(
        !slugs.contains(&"nsfw".to_string()),
        "empty source tag pruned: {slugs:?}"
    );
    assert!(slugs.contains(&"korea".to_string()));
}

#[test]
fn origin_and_favourite_filters_narrow_the_page() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &[russian_seed(1, "Seeded", "a")]))
        .unwrap();
    let own = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Mine".to_string(),
                    content: "^_^".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    catalog
        .with_conn(|conn| write::set_favorite(conn, own, true))
        .unwrap();

    let mine = SearchParamsDto {
        origin: Some(super::model::ArtOrigin::Local),
        ..Default::default()
    };
    assert_eq!(search_titles(&catalog, mine), vec!["Mine"]);

    let favorites = SearchParamsDto {
        favorite: Some(true),
        ..Default::default()
    };
    assert_eq!(search_titles(&catalog, favorites), vec!["Mine"]);
}

/// A v1 file carries one mixed counter and no folded keys. Opening it with a
/// v2 build must move the seeded counter aside, fill the keys and snapshot.
#[test]
fn v1_file_is_migrated_with_keys_and_counters_split() {
    let dir = tempfile::tempdir().unwrap();
    {
        let conn = rusqlite::Connection::open(dir.path().join("textdrop.db")).unwrap();
        conn.execute_batch(super::schema::SCHEMA_V1_FOR_TESTS)
            .unwrap();
        conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (1, 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO arts (source, title, content, author, copies, nsfw, origin, added_at)
             VALUES ('valoranttextart:7', 'Кот', '(=^..^=)', 'Автор', 77, 0, 'seed', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO arts (source, title, content, author, copies, nsfw, origin, added_at)
             VALUES (NULL, 'Mine', '^_^', NULL, 3, 0, 'local', 2)",
            [],
        )
        .unwrap();
    }

    let catalog = Catalog::open(dir.path()).unwrap();
    assert!(dir.path().join("textdrop.db.pre-v1").exists());

    let seeded = catalog
        .with_conn(|conn| {
            Ok(read::search(
                conn,
                &SearchParamsDto {
                    query: Some("кот".into()),
                    ..Default::default()
                },
            )?
            .items)
        })
        .unwrap();
    assert_eq!(seeded.len(), 1, "the folded key was backfilled");
    assert_eq!(seeded[0].copies, 0);
    assert_eq!(seeded[0].source_copies, 77);

    let own = catalog
        .with_conn(|conn| {
            Ok(read::search(
                conn,
                &SearchParamsDto {
                    origin: Some(super::model::ArtOrigin::Local),
                    ..Default::default()
                },
            )?
            .items)
        })
        .unwrap();
    assert_eq!(own[0].copies, 3, "a local counter stays local");
    assert_eq!(own[0].source_copies, 0);
}

/// The catalog is expected to grow past the seed: 10 000 rows must still page
/// and search without a table-wide sort per keystroke.
#[test]
fn ten_thousand_rows_stay_within_a_responsive_budget() {
    let catalog = Catalog::open_in_memory().unwrap();
    let arts: Vec<SeedArt> = (0..10_000)
        .map(|index| SeedArt {
            post_id: index,
            title: format!("Work {index}"),
            content: format!("line one {index}\nline two"),
            author: Some(format!("Author {}", index % 50)),
            copies: index % 977,
            created_at: None,
            tags: vec![SeedTag {
                title: "Text".to_string(),
                kind: CategoryKind::Type,
            }],
            nsfw: false,
        })
        .collect();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();

    let started = std::time::Instant::now();
    for page in 0..10 {
        let params = SearchParamsDto {
            query: Some("work 99".to_string()),
            sort: Some(SortOrder::Popular),
            limit: Some(48),
            offset: Some(page * 48),
            ..Default::default()
        };
        let result = catalog
            .with_conn(|conn| read::search(conn, &params))
            .unwrap();
        assert!(result.total > 0);
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(5),
        "ten searches over 10k rows took {elapsed:?}"
    );
}

#[test]
fn a_user_work_can_be_edited_and_deleted() {
    let catalog = Catalog::open_in_memory().unwrap();
    let id = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Кот".to_string(),
                    content: "(=^..^=)".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    catalog
        .with_conn(|conn| {
            write::update_art(
                conn,
                id,
                &super::model::UpdateArtInput {
                    title: "Пёс".to_string(),
                    content: "U・ᴥ・U".to_string(),
                    category_ids: vec![],
                    nsfw: true,
                },
            )
        })
        .unwrap();

    let art = catalog
        .with_conn(|conn| read::get(conn, id))
        .unwrap()
        .unwrap();
    assert_eq!(art.title, "Пёс");
    assert!(art.nsfw);
    // The folded key follows the edit.
    assert_eq!(
        search_titles(
            &catalog,
            SearchParamsDto {
                query: Some("пёс".into()),
                include_nsfw: Some(true),
                ..Default::default()
            }
        ),
        vec!["Пёс"]
    );

    catalog
        .with_conn(|conn| write::delete_art(conn, id))
        .unwrap();
    assert!(catalog
        .with_conn(|conn| read::get(conn, id))
        .unwrap()
        .is_none());
}

#[test]
fn seeded_work_refuses_edit_and_delete() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &[russian_seed(1, "Seeded", "a")]))
        .unwrap();
    let id = catalog
        .with_conn(|conn| Ok(read::search(conn, &SearchParamsDto::default())?.items[0].id))
        .unwrap();

    let edited = catalog.with_conn(|conn| {
        write::update_art(
            conn,
            id,
            &super::model::UpdateArtInput {
                title: "Hacked".to_string(),
                content: "x".to_string(),
                category_ids: vec![],
                nsfw: false,
            },
        )
    });
    assert!(matches!(edited, Err(AppError::Validation(_))));
    let deleted = catalog.with_conn(|conn| write::delete_art(conn, id));
    assert!(matches!(deleted, Err(AppError::Validation(_))));
    assert!(catalog
        .with_conn(|conn| read::get(conn, id))
        .unwrap()
        .is_some());
}

#[test]
fn editing_a_missing_work_is_not_found() {
    let catalog = Catalog::open_in_memory().unwrap();
    let result = catalog.with_conn(|conn| {
        write::update_art(
            conn,
            404,
            &super::model::UpdateArtInput {
                title: "x".to_string(),
                content: "y".to_string(),
                category_ids: vec![],
                nsfw: false,
            },
        )
    });
    assert!(matches!(result, Err(AppError::NotFound(_))));
    assert!(matches!(
        catalog.with_conn(|conn| write::delete_art(conn, 404)),
        Err(AppError::NotFound(_))
    ));
}

#[test]
fn duplicate_probe_finds_the_same_text_under_another_title() {
    let catalog = Catalog::open_in_memory().unwrap();
    let id = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "First".to_string(),
                    content: "(=^..^=)  \n\n".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    let found = catalog
        .with_conn(|conn| write::find_duplicate(conn, "(=^..^=)"))
        .unwrap();
    assert_eq!(found, Some(id));
    assert_eq!(
        catalog
            .with_conn(|conn| write::find_duplicate(conn, "different"))
            .unwrap(),
        None
    );
}

#[test]
fn export_and_import_round_trip_the_collection() {
    let source = Catalog::open_in_memory().unwrap();
    source
        .with_conn(|conn| write::upsert_seed(conn, &[russian_seed(1, "Кот", "Автор")]))
        .unwrap();
    let custom = source
        .with_conn(|conn| write::create_category(conn, "My own"))
        .unwrap();
    let own = source
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Mine".to_string(),
                    content: "^_^".to_string(),
                    category_ids: vec![custom.id],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    source
        .with_conn(|conn| {
            write::set_favorite(conn, own, true)?;
            write::increment_copies(conn, own)
        })
        .unwrap();

    let export = source.with_conn(write::export_catalog).unwrap();
    let json = serde_json::to_string(&export).unwrap();
    let parsed: super::model::CatalogExport = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, export);

    let target = Catalog::open_in_memory().unwrap();
    let summary = target
        .with_conn(|conn| write::import_catalog(conn, &parsed))
        .unwrap();
    assert_eq!(summary.arts_added, 2);
    assert_eq!(summary.categories_added, export.categories.len() as i64);

    let titles = search_titles(
        &target,
        SearchParamsDto {
            sort: Some(SortOrder::Title),
            ..Default::default()
        },
    );
    // Byte order of the folded keys: Latin before Cyrillic, on both sides.
    assert_eq!(titles, vec!["Mine", "Кот"]);

    let imported_own = target
        .with_conn(|conn| {
            Ok(read::search(
                conn,
                &SearchParamsDto {
                    origin: Some(super::model::ArtOrigin::Local),
                    ..Default::default()
                },
            )?
            .items)
        })
        .unwrap();
    assert!(imported_own[0].favorite);
    assert_eq!(imported_own[0].copies, 1);
    assert_eq!(imported_own[0].categories.len(), 1);

    // A second import is a no-op, not a duplicate.
    let again = target
        .with_conn(|conn| write::import_catalog(conn, &parsed))
        .unwrap();
    assert_eq!(again.arts_added, 0);
    assert_eq!(again.arts_updated, 2);
}

#[test]
fn import_refuses_a_foreign_document_and_a_newer_schema() {
    let catalog = Catalog::open_in_memory().unwrap();
    let mut export = catalog.with_conn(write::export_catalog).unwrap();
    export.format = "something-else".to_string();
    assert!(matches!(
        catalog.with_conn(|conn| write::import_catalog(conn, &export)),
        Err(AppError::Validation(_))
    ));

    let mut newer = catalog.with_conn(write::export_catalog).unwrap();
    newer.schema = super::schema::CURRENT_VERSION + 1;
    assert!(matches!(
        catalog.with_conn(|conn| write::import_catalog(conn, &newer)),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn import_keeps_the_larger_local_counter() {
    let catalog = Catalog::open_in_memory().unwrap();
    let id = catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Mine".to_string(),
                    content: "^_^".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();
    catalog
        .with_conn(|conn| {
            for _ in 0..5 {
                write::increment_copies(conn, id)?;
            }
            Ok(())
        })
        .unwrap();

    let mut export = catalog.with_conn(write::export_catalog).unwrap();
    export.arts[0].copies = 2;
    catalog
        .with_conn(|conn| write::import_catalog(conn, &export))
        .unwrap();
    let art = catalog
        .with_conn(|conn| read::get(conn, id))
        .unwrap()
        .unwrap();
    assert_eq!(art.copies, 5, "merging must not lose copies");
}
