//! Тесты слоя базы: миграции, сид-upsert, фильтры поиска, валидация.

use super::model::{AddArtInput, SearchParamsDto};
use super::{read, write, Catalog};
use crate::services::seed::{SeedArt, SeedTag};

fn seed_arts() -> Vec<SeedArt> {
    vec![
        SeedArt {
            post_id: 1,
            title: "Кот".to_string(),
            content: "/\\_/\\\n( o.o )".to_string(),
            author: Some("Автор".to_string()),
            copies: 42,
            created_at: Some(1_700_000_000),
            tags: vec![
                SeedTag {
                    title: "Cartoon".to_string(),
                    kind: "type".to_string(),
                },
                SeedTag {
                    title: "Korea".to_string(),
                    kind: "region".to_string(),
                },
            ],
            nsfw: false,
        },
        SeedArt {
            post_id: 2,
            title: "Ругательство".to_string(),
            content: "█▓▒░".to_string(),
            author: None,
            copies: 7,
            created_at: None,
            tags: vec![SeedTag {
                title: "NSFW".to_string(),
                kind: "type".to_string(),
            }],
            nsfw: true,
        },
    ]
}

#[test]
fn migration_sets_version_one() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(super::schema::current_version)
        .map(|version| assert_eq!(version, 1))
        .unwrap();
}

#[test]
fn seed_upsert_is_idempotent_and_keeps_user_arts() {
    let catalog = Catalog::open_in_memory().unwrap();
    let arts = seed_arts();

    let (inserted, updated) = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!((inserted, updated), (2, 0));

    // Пользовательская работа не имеет source и не участвует в upsert.
    catalog
        .with_conn(|conn| {
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Моё".to_string(),
                    content: "(^_^)".to_string(),
                    category_ids: vec![],
                    nsfw: false,
                },
            )
        })
        .unwrap();

    let (inserted, updated) = catalog
        .with_conn(|conn| write::upsert_seed(conn, &arts))
        .unwrap();
    assert_eq!((inserted, updated), (0, 2));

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
    assert_eq!(safe.total, 1, "без include_nsfw выдача строго безопасная");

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

    let cartoon = catalog
        .with_conn(|conn| {
            let category_id = read::categories(conn)
                .unwrap()
                .into_iter()
                .find(|c| c.slug == "cartoon")
                .unwrap()
                .id;
            read::search(
                conn,
                &SearchParamsDto {
                    category_id: Some(category_id),
                    include_nsfw: Some(true),
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(cartoon.total, 1);
    assert_eq!(cartoon.items[0].title, "Кот");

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
    assert_eq!(by_query.total, 1, "LIKE ищет и по контенту арта");
}

#[test]
fn similar_returns_arts_sharing_categories() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();
    let third = catalog
        .with_conn(|conn| {
            let cartoon_id = read::categories(conn)
                .unwrap()
                .into_iter()
                .find(|c| c.slug == "cartoon")
                .unwrap()
                .id;
            write::add_art(
                conn,
                &AddArtInput {
                    title: "Ещё кот".to_string(),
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
    assert!(matches!(empty, Err(crate::error::AppError::Validation(_))));

    let overlong = catalog.with_conn(|conn| {
        write::add_art(
            conn,
            &AddArtInput {
                title: "ок".to_string(),
                content: "x".repeat(20_001),
                category_ids: vec![],
                nsfw: false,
            },
        )
    });
    assert!(matches!(
        overlong,
        Err(crate::error::AppError::Validation(_))
    ));

    let unknown_category = catalog.with_conn(|conn| {
        write::add_art(
            conn,
            &AddArtInput {
                title: "ок".to_string(),
                content: "(^_^)".to_string(),
                category_ids: vec![999],
                nsfw: false,
            },
        )
    });
    assert!(matches!(
        unknown_category,
        Err(crate::error::AppError::Validation(_))
    ));
}

#[test]
fn increment_copies_reports_missing_art() {
    let catalog = Catalog::open_in_memory().unwrap();
    let result = catalog.with_conn(|conn| write::increment_copies(conn, 777));
    assert!(matches!(result, Err(crate::error::AppError::NotFound(_))));
}

#[test]
fn rerun_repairs_stored_seed_content() {
    let catalog = Catalog::open_in_memory().unwrap();
    catalog
        .with_conn(|conn| write::upsert_seed(conn, &seed_arts()))
        .unwrap();

    // Источник «починил» контент: повторный сид обновляет строку, а не плодит дубль.
    let mut repaired = seed_arts();
    repaired[0].content = "/\\_/\\\n( o.o )\n > ^ <".to_string();
    let (inserted, updated) = catalog
        .with_conn(|conn| write::upsert_seed(conn, &repaired))
        .unwrap();
    assert_eq!((inserted, updated), (0, 2));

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
    assert_eq!(page.total, 1, "обновлённый контент доступен в поиске");
}

#[test]
fn create_category_dedups_by_slug_and_validates() {
    let catalog = Catalog::open_in_memory().unwrap();
    let created = catalog
        .with_conn(|conn| write::create_category(conn, "Мои котики"))
        .unwrap();
    assert_eq!(created.kind, "custom");

    let same = catalog
        .with_conn(|conn| write::create_category(conn, "мои-котики!"))
        .unwrap();
    assert_eq!(same.id, created.id, "тот же слаг не создаёт дубль");

    let empty = catalog.with_conn(|conn| write::create_category(conn, "   "));
    assert!(matches!(empty, Err(crate::error::AppError::Validation(_))));
}

#[test]
fn slugify_collapses_symbols_and_lowercases() {
    assert_eq!(write::slugify("Trash Talk"), "trash-talk");
    assert_eq!(write::slugify("  20RR   Delivery! "), "20rr-delivery");
    assert_eq!(write::slugify("한국"), "한국");
    assert_eq!(write::slugify("!!!"), "");
}
