//! T044 — US3 contract tests: edit, PUT replace, archive idempotency, comments CRUD.

mod common;

use common::spawn_api;
use serde_json::{json, Value};

async fn mk_card(api: &common::ApiHarness, title: &str) -> Value {
    api.client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": title }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

#[tokio::test]
async fn patch_accepts_arbitrary_subsets() {
    let api = spawn_api().await;
    let card = mk_card(&api, "x").await;
    let id = card["id"].as_i64().unwrap();

    let p1: Value = api
        .client
        .patch(format!("{}/api/cards/{}", api.base_url, id))
        .json(&json!({ "title": "renamed" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(p1["title"], "renamed");

    let p2: Value = api
        .client
        .patch(format!("{}/api/cards/{}", api.base_url, id))
        .json(&json!({ "tags": ["a", "b"], "category": "research", "description": "body" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(p2["tags"], json!(["a", "b"]));
    assert_eq!(p2["category"], "research");
    assert_eq!(p2["description"], "body");
    assert_eq!(p2["title"], "renamed"); // unchanged
}

#[tokio::test]
async fn put_replaces_all_writable_fields() {
    let api = spawn_api().await;
    let card = mk_card(&api, "before").await;
    let id = card["id"].as_i64().unwrap();

    let replaced: Value = api
        .client
        .put(format!("{}/api/cards/{}", api.base_url, id))
        .json(&json!({
            "title": "after",
            "status": "Research",
            "project": "p",
            "category": "c",
            "tags": ["t1"],
            "description": "d",
            "archived": false
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(replaced["title"], "after");
    assert_eq!(replaced["status"], "Research");
    assert_eq!(replaced["project"], "p");
    assert_eq!(replaced["category"], "c");
    assert_eq!(replaced["tags"], json!(["t1"]));
    assert_eq!(replaced["description"], "d");
    assert_eq!(replaced["archived"], false);
}

#[tokio::test]
async fn archive_and_unarchive_are_idempotent() {
    let api = spawn_api().await;
    let id = mk_card(&api, "z").await["id"].as_i64().unwrap();

    for _ in 0..2 {
        let res = api
            .client
            .post(format!("{}/api/cards/{}/archive", api.base_url, id))
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
        let body: Value = res.json().await.unwrap();
        assert_eq!(body["archived"], true);
    }
    for _ in 0..2 {
        let res = api
            .client
            .post(format!("{}/api/cards/{}/unarchive", api.base_url, id))
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
        let body: Value = res.json().await.unwrap();
        assert_eq!(body["archived"], false);
    }
}

#[tokio::test]
async fn comments_crud_full_loop() {
    let api = spawn_api().await;
    let card_id = mk_card(&api, "with-comments").await["id"].as_i64().unwrap();

    // Initially empty.
    let listed: Value = api
        .client
        .get(format!("{}/api/cards/{}/comments", api.base_url, card_id))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(listed.as_array().unwrap().is_empty());

    // Create.
    let res = api
        .client
        .post(format!("{}/api/cards/{}/comments", api.base_url, card_id))
        .json(&json!({ "body": "first" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let created: Value = res.json().await.unwrap();
    let cid = created["id"].as_i64().unwrap();
    assert_eq!(created["body"], "first");

    // Empty body → 400.
    let res = api
        .client
        .post(format!("{}/api/cards/{}/comments", api.base_url, card_id))
        .json(&json!({ "body": "   " }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 400);

    // Patch.
    let edited: Value = api
        .client
        .patch(format!("{}/api/comments/{}", api.base_url, cid))
        .json(&json!({ "body": "edited" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(edited["body"], "edited");

    // Delete.
    let res = api
        .client
        .delete(format!("{}/api/comments/{}", api.base_url, cid))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 204);

    let after: Value = api
        .client
        .get(format!("{}/api/cards/{}/comments", api.base_url, card_id))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(after.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn comments_on_missing_card_return_404() {
    let api = spawn_api().await;
    let res = api
        .client
        .post(format!("{}/api/cards/99999/comments", api.base_url))
        .json(&json!({ "body": "hi" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);
}
