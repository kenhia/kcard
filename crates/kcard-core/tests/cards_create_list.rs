//! T017 — US1 acceptance: create + list defaults.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, CardStatus, NewCard};

#[tokio::test]
async fn create_card_defaults_to_backlog_and_unarchived() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "Read paper X".into(),
            ..Default::default()
        },
    )
    .await
    .expect("create");

    assert_eq!(card.title, "Read paper X");
    assert_eq!(card.status, CardStatus::Backlog);
    assert!(!card.archived);
    assert!(card.rank < rust_decimal::Decimal::from(0));
    assert!(card.created_at <= card.updated_at);
}

#[tokio::test]
async fn create_card_rejects_empty_or_whitespace_title() {
    let db = pg_pool().await;
    let err = CardRepo::create(
        &db.pool,
        NewCard {
            title: "   ".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap_err();
    assert_eq!(err.error_code(), "validation_error");
}

#[tokio::test]
async fn create_card_trims_title() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "  trimmed  ".into(),
            ..Default::default()
        },
    )
    .await
    .expect("create");
    assert_eq!(card.title, "trimmed");
}

#[tokio::test]
async fn list_defaults_excludes_cut_and_archived() {
    let db = pg_pool().await;
    let a = CardRepo::create(
        &db.pool,
        NewCard {
            title: "keep".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let b = CardRepo::create(
        &db.pool,
        NewCard {
            title: "to-cut".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let c = CardRepo::create(
        &db.pool,
        NewCard {
            title: "to-archive".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    CardRepo::update_status(&db.pool, b.id, CardStatus::Cut)
        .await
        .unwrap();
    CardRepo::archive(&db.pool, c.id).await.unwrap();

    let default_list = CardRepo::list(&db.pool, Default::default()).await.unwrap();
    let ids: Vec<i64> = default_list.iter().map(|c| c.id).collect();
    assert!(ids.contains(&a.id));
    assert!(!ids.contains(&b.id));
    assert!(!ids.contains(&c.id));

    let with_cut = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            include_cut: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(with_cut.iter().any(|x| x.id == b.id));

    let with_archived = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            include_archived: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(with_archived.iter().any(|x| x.id == c.id));
}
