//! T034 — Filter and search across the full filter surface.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, ListFilter, NewCard};

#[tokio::test]
async fn filter_by_project_category_tags_and_search() {
    let db = pg_pool().await;
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "Read paper X".into(),
            project: Some("research".into()),
            category: Some("paper".into()),
            tags: Some(vec!["ml".into(), "llm".into()]),
            description: Some("important context here".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "Buy groceries".into(),
            project: Some("home".into()),
            tags: Some(vec!["errand".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // project filter
    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            project: Some("research".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].title, "Read paper X");

    // tag AND filter — both tags must be present
    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            tags: Some(vec!["ml".into(), "llm".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 1);

    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            tags: Some(vec!["ml".into(), "missing".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(r.is_empty());

    // substring search over title + description
    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            q: Some("paper".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 1);
    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            q: Some("important".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 1);

    // case-insensitive
    let r = CardRepo::list(
        &db.pool,
        ListFilter {
            q: Some("PAPER".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 1);
}

/// T029 edge case: ILIKE wildcards and SQL-special characters in `q`
/// must be treated as literal substrings, not patterns.
#[tokio::test]
async fn search_treats_special_chars_as_literals() {
    let db = pg_pool().await;
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "needs 100% effort".into(),
            description: Some("don't forget the _underscore_ and (parens)".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // Confusable row: would match if `_` were a single-char wildcard.
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "Xunderscore".into(),
            description: Some("zone".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // Confusable row: would match if `%` collapsed to "anything".
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "needs 100 effort".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    for needle in ["100%", "_underscore_", "(parens)", "don't"] {
        let r = CardRepo::list(
            &db.pool,
            ListFilter {
                q: Some(needle.into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            r.len(),
            1,
            "needle {needle:?} should match exactly one card"
        );
    }
}

#[tokio::test]
async fn distinct_metadata_endpoints() {
    let db = pg_pool().await;
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "a".into(),
            project: Some("research".into()),
            category: Some("paper".into()),
            tags: Some(vec!["ml".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "b".into(),
            project: Some("home".into()),
            tags: Some(vec!["errand".into(), "ml".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let projects = CardRepo::list_projects(&db.pool).await.unwrap();
    assert_eq!(projects, vec!["home".to_string(), "research".to_string()]);

    let categories = CardRepo::list_categories(&db.pool).await.unwrap();
    assert_eq!(categories, vec!["paper".to_string()]);

    let mut tags = CardRepo::list_tags(&db.pool).await.unwrap();
    tags.sort();
    assert_eq!(tags, vec!["errand".to_string(), "ml".to_string()]);
}
