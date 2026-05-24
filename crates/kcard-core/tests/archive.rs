//! T043 — Archive idempotent; orthogonal to status; comments untouched.

mod common;

use common::pg_pool;
use kcard_core::{CardRepo, CommentRepo, NewCard};

#[tokio::test]
async fn archive_is_idempotent_and_orthogonal_to_status() {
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
    CommentRepo::create(&db.pool, card.id, "note")
        .await
        .unwrap();

    let a1 = CardRepo::archive(&db.pool, card.id).await.unwrap();
    let a2 = CardRepo::archive(&db.pool, card.id).await.unwrap();
    assert!(a1.archived);
    assert!(a2.archived);
    assert_eq!(a1.status, a2.status);

    let u1 = CardRepo::unarchive(&db.pool, card.id).await.unwrap();
    let u2 = CardRepo::unarchive(&db.pool, card.id).await.unwrap();
    assert!(!u1.archived);
    assert!(!u2.archived);

    // Soft removals don't touch comments.
    let comments = CommentRepo::list_for_card(&db.pool, card.id).await.unwrap();
    assert_eq!(comments.len(), 1);
}
