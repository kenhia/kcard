//! T018 — Invariant I6: status change auto-ranks to top of new column.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, CardStatus, NewCard};

#[tokio::test]
async fn status_change_ranks_above_existing_column_members() {
    let db = pg_pool().await;

    // Seed: two cards already in Active.
    let _a = CardRepo::create(
        &db.pool,
        NewCard {
            title: "a".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let _b = CardRepo::create(
        &db.pool,
        NewCard {
            title: "b".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // New card in Backlog → move to Active.
    let c = CardRepo::create(
        &db.pool,
        NewCard {
            title: "c".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let moved = CardRepo::update_status(&db.pool, c.id, CardStatus::Active)
        .await
        .unwrap();

    let active = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            status: Some(vec![CardStatus::Active]),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // `c` should be first (lowest rank) in Active.
    assert_eq!(active.first().map(|c| c.id), Some(moved.id));
}
