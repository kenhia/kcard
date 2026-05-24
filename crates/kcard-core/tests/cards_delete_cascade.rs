//! T046b — Hard delete cascades to comments when gate is ON (FR-009).

mod common;

use common::pg_pool;
use kcard_core::{set_destructive_delete, CardRepo, CommentRepo, NewCard};

#[tokio::test]
async fn delete_blocked_when_gate_off() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "c".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let err = CardRepo::delete(&db.pool, card.id).await.unwrap_err();
    assert_eq!(err.error_code(), "delete_disabled");

    // The card and its row should still exist.
    let _ = CardRepo::get(&db.pool, card.id)
        .await
        .expect("card still present");
}

#[tokio::test]
async fn delete_cascades_to_comments_when_gate_on() {
    let db = pg_pool().await;
    let card = CardRepo::create(
        &db.pool,
        NewCard {
            title: "c".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    CommentRepo::create(&db.pool, card.id, "one").await.unwrap();
    CommentRepo::create(&db.pool, card.id, "two").await.unwrap();

    set_destructive_delete(&db.pool, true).await.unwrap();
    CardRepo::delete(&db.pool, card.id)
        .await
        .expect("delete succeeds");

    let err = CardRepo::get(&db.pool, card.id).await.unwrap_err();
    assert_eq!(err.error_code(), "not_found");

    let remaining = CommentRepo::list_for_card(&db.pool, card.id).await.unwrap();
    assert!(
        remaining.is_empty(),
        "comments should cascade-delete with the card"
    );
}
