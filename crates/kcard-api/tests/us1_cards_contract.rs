//! T020 — US1 contract tests: cards create/list/patch over HTTP.

mod common;

use common::spawn_api;
use serde_json::{json, Value};

#[tokio::test]
async fn create_card_with_title_only_returns_201_and_card_shape() {
    let api = spawn_api().await;
    let res = api
        .client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": "first card" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let body: Value = res.json().await.unwrap();
    for key in [
        "id",
        "title",
        "status",
        "tags",
        "description",
        "archived",
        "rank",
        "created_at",
        "updated_at",
    ] {
        assert!(body.get(key).is_some(), "missing field {key}: {body}");
    }
    assert_eq!(body["title"], "first card");
    assert_eq!(body["status"], "Backlog");
    assert_eq!(body["archived"], false);
}

#[tokio::test]
async fn create_card_with_empty_title_returns_400_validation_error() {
    let api = spawn_api().await;
    let res = api
        .client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": "   " }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["error"]["code"], "validation_error");
}

#[tokio::test]
async fn list_cards_honors_status_include_cut_and_archived() {
    let api = spawn_api().await;
    let mk = |t: &str| {
        api.client
            .post(format!("{}/api/cards", api.base_url))
            .json(&json!({ "title": t }))
            .send()
    };

    let keep: Value = mk("keep").await.unwrap().json().await.unwrap();
    let cut: Value = mk("cut").await.unwrap().json().await.unwrap();
    let arch: Value = mk("arch").await.unwrap().json().await.unwrap();

    // move "cut" -> Cut via PATCH
    let res = api
        .client
        .patch(format!("{}/api/cards/{}", api.base_url, cut["id"]))
        .json(&json!({ "status": "Cut" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    // archive "arch"
    let res = api
        .client
        .post(format!("{}/api/cards/{}/archive", api.base_url, arch["id"]))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    // default list omits Cut + archived
    let body: Value = api
        .client
        .get(format!("{}/api/cards", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ids: Vec<i64> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_i64().unwrap())
        .collect();
    assert!(ids.contains(&keep["id"].as_i64().unwrap()));
    assert!(!ids.contains(&cut["id"].as_i64().unwrap()));
    assert!(!ids.contains(&arch["id"].as_i64().unwrap()));

    // include_cut=true exposes Cut
    let body: Value = api
        .client
        .get(format!("{}/api/cards?include_cut=true", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ids: Vec<i64> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_i64().unwrap())
        .collect();
    assert!(ids.contains(&cut["id"].as_i64().unwrap()));

    // status[]=Backlog filters
    let body: Value = api
        .client
        .get(format!("{}/api/cards?status=Backlog", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    for c in body.as_array().unwrap() {
        assert_eq!(c["status"], "Backlog");
    }
}

#[tokio::test]
async fn patch_status_only_auto_ranks_to_top_of_new_column() {
    let api = spawn_api().await;
    // existing card already in Active
    let existing: Value = api
        .client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": "a" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    api.client
        .patch(format!("{}/api/cards/{}", api.base_url, existing["id"]))
        .json(&json!({ "status": "Active" }))
        .send()
        .await
        .unwrap();

    let mover: Value = api
        .client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": "mover" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let moved: Value = api
        .client
        .patch(format!("{}/api/cards/{}", api.base_url, mover["id"]))
        .json(&json!({ "status": "Active" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(moved["status"], "Active");

    let active: Value = api
        .client
        .get(format!("{}/api/cards?status=Active", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let first_id = active.as_array().unwrap().first().unwrap()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(first_id, mover["id"].as_i64().unwrap());
}

#[tokio::test]
async fn patch_invalid_status_returns_400() {
    let api = spawn_api().await;
    let card: Value = api
        .client
        .post(format!("{}/api/cards", api.base_url))
        .json(&json!({ "title": "x" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let res = api
        .client
        .patch(format!("{}/api/cards/{}", api.base_url, card["id"]))
        .json(&json!({ "status": "Bogus" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 400);
}
