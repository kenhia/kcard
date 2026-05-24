//! T042 — Comment CRUD invariants.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, CommentRepo, NewCard};

#[tokio::test]
async fn comments_chronological_with_edit_marker() {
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

    let c1 = CommentRepo::create(&db.pool, card.id, "first")
        .await
        .unwrap();
    let c2 = CommentRepo::create(&db.pool, card.id, "second")
        .await
        .unwrap();

    let listed = CommentRepo::list_for_card(&db.pool, card.id).await.unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, c1.id);
    assert_eq!(listed[1].id, c2.id);
    assert!(!listed[0].is_edited());

    // sleep a tick so updated_at strictly advances
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    let edited = CommentRepo::update(&db.pool, c1.id, "first (edited)")
        .await
        .unwrap();
    assert!(edited.is_edited());

    CommentRepo::delete(&db.pool, c2.id).await.unwrap();
    let after_delete = CommentRepo::list_for_card(&db.pool, card.id).await.unwrap();
    assert_eq!(after_delete.len(), 1);
}

#[tokio::test]
async fn comment_create_rejects_empty_body() {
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
    let err = CommentRepo::create(&db.pool, card.id, "   ")
        .await
        .unwrap_err();
    assert_eq!(err.error_code(), "validation_error");
}
