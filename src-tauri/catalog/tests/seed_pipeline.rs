//! End-to-end domain test: captured source page -> parser -> storage -> reads.
//!
//! No network and no Tauri: the fixture is the same snapshot the parser unit
//! tests use, so a regression in either layer shows up here as well.

use std::collections::HashMap;

use textdrop_catalog::db::model::{SearchParamsDto, SortOrder};
use textdrop_catalog::db::{read, write, Catalog};
use textdrop_catalog::seed::valorant;

const FIXTURE: &str = include_str!("fixtures/vta_browse_snapshot.html");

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
fn seeded_snapshot_is_searchable_and_paginated() {
    let arts = valorant::parse_browse(FIXTURE, &tag_names()).unwrap();
    let catalog = Catalog::open_in_memory().unwrap();
    let (inserted, updated) = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!((inserted, updated), (105, 0));

    let safe = catalog
        .with_conn(|conn| read::search(conn, &SearchParamsDto::default()))
        .unwrap();
    let all = catalog
        .with_conn(|conn| {
            read::search(
                conn,
                &SearchParamsDto {
                    include_nsfw: Some(true),
                    limit: Some(200),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(all.total, 105);
    assert!(
        safe.total < all.total,
        "the NSFW gate hides part of the page"
    );
    assert!(safe.items.iter().all(|art| !art.nsfw));
    assert_eq!(safe.items.len(), 48, "the default page size is 48");

    // Walking the whole catalog with the default page size must visit every
    // row exactly once, and every item must carry its own categories.
    let mut seen: Vec<i64> = Vec::new();
    let mut offset = 0;
    loop {
        let page = catalog
            .with_conn(|conn| {
                read::search(
                    conn,
                    &SearchParamsDto {
                        include_nsfw: Some(true),
                        sort: Some(SortOrder::New),
                        offset: Some(offset),
                        ..Default::default()
                    },
                )
            })
            .unwrap();
        if page.items.is_empty() {
            break;
        }
        for item in &page.items {
            let expected = catalog
                .with_conn(|conn| read::categories_of(conn, item.id))
                .unwrap();
            assert_eq!(item.categories, expected, "art {} categories", item.id);
        }
        seen.extend(page.items.iter().map(|item| item.id));
        offset += page.items.len() as i64;
    }
    assert_eq!(seen.len(), 105);
    let unique: std::collections::HashSet<i64> = seen.iter().copied().collect();
    assert_eq!(unique.len(), 105);
}

#[test]
fn reseeding_the_same_snapshot_refreshes_instead_of_duplicating() {
    let arts = valorant::parse_browse(FIXTURE, &tag_names()).unwrap();
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    let (inserted, updated) = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!((inserted, updated), (0, 105));

    let categories = catalog.with_conn(read::categories).unwrap();
    let slugs: std::collections::HashSet<&str> =
        categories.iter().map(|c| c.slug.as_str()).collect();
    assert_eq!(
        slugs.len(),
        categories.len(),
        "the tag dictionary has no duplicates"
    );
}
