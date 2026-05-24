//! T041 — Partial updates apply only the fields supplied, `updated_at`
//! advances, and a status change still auto-ranks the card to the top of
//! the destination column (Invariant I6).

mod common;

use common::pg_pool;
use kcard_core::{CardPatch, CardRepo, CardStatus, NewCard};

#[tokio::test]
async fn partial_update_changes_only_supplied_fields() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "draft".into(),
            project: Some("research".into()),
            tags: Some(vec!["ml".into()]),
            description: Some("v1".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let updated = CardRepo::update(
        &db.pool,
        card.id,
        CardPatch {
            title: Some("final".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    assert_eq!(updated.title, "final");
    assert_eq!(updated.project.as_deref(), Some("research"));
    assert_eq!(updated.tags, vec!["ml".to_string()]);
    assert_eq!(updated.description, "v1");
    assert!(updated.updated_at >= card.updated_at);
}

#[tokio::test]
async fn status_change_via_patch_auto_ranks_to_top() {
    let db = pg_pool().await;
    let _existing = CardRepo::create(
        &db.pool,
        NewCard {
            title: "already in Active".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let moving = CardRepo::create(
        &db.pool,
        NewCard {
            title: "promote me".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let promoted = CardRepo::update(
        &db.pool,
        moving.id,
        CardPatch {
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(promoted.status, CardStatus::Active);

    let active = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            status: Some(vec![CardStatus::Active]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        active.first().map(|c| c.id),
        Some(moving.id),
        "moved card lands at top"
    );
}

#[tokio::test]
async fn empty_title_patch_rejected() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "x".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let err = CardRepo::update(
        &db.pool,
        card.id,
        CardPatch {
            title: Some("   ".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(err, kcard_core::CoreError::Validation { .. }));
}
