//! T046a — FR-033: manual rank reorder within the same column.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, CardStatus, NewCard, RankPlacement};

async fn seed3(pool: &sqlx::PgPool) -> (i64, i64, i64) {
    let a = CardRepo::create(
        pool,
        NewCard {
            title: "a".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let b = CardRepo::create(
        pool,
        NewCard {
            title: "b".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let c = CardRepo::create(
        pool,
        NewCard {
            title: "c".into(),
            status: Some(CardStatus::Active),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    (a.id, b.id, c.id)
}

#[tokio::test]
async fn reorder_to_top_moves_card_to_first_position() {
    let db = pg_pool().await;
    let (a, _b, c) = seed3(&db.pool).await;

    CardRepo::reorder(&db.pool, a, RankPlacement::ToTop)
        .await
        .unwrap();
    let ordered = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            status: Some(vec![CardStatus::Active]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(ordered.first().unwrap().id, a);
    assert_ne!(ordered.first().unwrap().id, c);
}

#[tokio::test]
async fn reorder_before_neighbor_lands_above_them() {
    let db = pg_pool().await;
    let (a, b, _c) = seed3(&db.pool).await;
    CardRepo::reorder(&db.pool, a, RankPlacement::Before { other_id: b })
        .await
        .unwrap();
    let ordered = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            status: Some(vec![CardStatus::Active]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pos_a = ordered.iter().position(|c| c.id == a).unwrap();
    let pos_b = ordered.iter().position(|c| c.id == b).unwrap();
    assert!(pos_a < pos_b);
}

#[tokio::test]
async fn reorder_after_neighbor_lands_below_them() {
    let db = pg_pool().await;
    let (a, _b, c) = seed3(&db.pool).await;
    CardRepo::reorder(&db.pool, a, RankPlacement::After { other_id: c })
        .await
        .unwrap();
    let ordered = CardRepo::list(
        &db.pool,
        kcard_core::ListFilter {
            status: Some(vec![CardStatus::Active]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pos_a = ordered.iter().position(|x| x.id == a).unwrap();
    let pos_c = ordered.iter().position(|x| x.id == c).unwrap();
    assert!(pos_a > pos_c);
}
