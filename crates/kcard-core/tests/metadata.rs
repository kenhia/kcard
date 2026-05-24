//! T030 — Distinct metadata endpoints return sorted unique non-empty values.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, NewCard};

#[tokio::test]
async fn metadata_distinct_sorted_non_empty() {
    let db = pg_pool().await;

    CardRepo::create(
        &db.pool,
        NewCard {
            title: "a".into(),
            project: Some("zeta".into()),
            category: Some("paper".into()),
            tags: Some(vec!["ml".into(), "llm".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "b".into(),
            project: Some("alpha".into()),
            category: Some("paper".into()),
            tags: Some(vec!["ml".into()]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // A card with no project/category/tags must not introduce empty entries.
    CardRepo::create(
        &db.pool,
        NewCard {
            title: "c".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let projects = CardRepo::list_projects(&db.pool).await.unwrap();
    assert_eq!(projects, vec!["alpha".to_string(), "zeta".to_string()]);
    assert!(!projects.iter().any(|s| s.is_empty()));

    let categories = CardRepo::list_categories(&db.pool).await.unwrap();
    assert_eq!(categories, vec!["paper".to_string()]);

    let tags = CardRepo::list_tags(&db.pool).await.unwrap();
    assert_eq!(tags, vec!["llm".to_string(), "ml".to_string()]);
}
