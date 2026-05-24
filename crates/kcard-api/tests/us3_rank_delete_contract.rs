//! T046c — US3 contract tests: rank placements + destructive delete gate.

mod common;

use common::spawn_api;
use serde_json::{json, Value};

async fn mk(api: &common::ApiHarness, title: &str) -> Value {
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
async fn rank_to_top_returns_updated_card() {
    let api = spawn_api().await;
    let a = mk(&api, "a").await;
    let _b = mk(&api, "b").await;
    let id = a["id"].as_i64().unwrap();

    let res = api
        .client
        .post(format!("{}/api/cards/{}/rank", api.base_url, id))
        .json(&json!({ "to_top": true }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["id"], id);

    let listed: Value = api
        .client
        .get(format!("{}/api/cards?status=Backlog", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(listed.as_array().unwrap()[0]["id"], id);
}

#[tokio::test]
async fn rank_before_and_after_place_relative_to_neighbor() {
    let api = spawn_api().await;
    let a = mk(&api, "a").await;
    let b = mk(&api, "b").await;
    let c = mk(&api, "c").await;
    let (a_id, b_id, c_id) = (
        a["id"].as_i64().unwrap(),
        b["id"].as_i64().unwrap(),
        c["id"].as_i64().unwrap(),
    );

    // place a before b
    let res = api
        .client
        .post(format!("{}/api/cards/{}/rank", api.base_url, a_id))
        .json(&json!({ "before_id": b_id }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    // place c after b
    let res = api
        .client
        .post(format!("{}/api/cards/{}/rank", api.base_url, c_id))
        .json(&json!({ "after_id": b_id }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    let listed: Value = api
        .client
        .get(format!("{}/api/cards?status=Backlog", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ids: Vec<i64> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_i64().unwrap())
        .collect();
    let pa = ids.iter().position(|&i| i == a_id).unwrap();
    let pb = ids.iter().position(|&i| i == b_id).unwrap();
    let pc = ids.iter().position(|&i| i == c_id).unwrap();
    assert!(pa < pb, "a should come before b ({ids:?})");
    assert!(pb < pc, "b should come before c ({ids:?})");
}

#[tokio::test]
async fn rank_with_no_placement_returns_400() {
    let api = spawn_api().await;
    let id = mk(&api, "x").await["id"].as_i64().unwrap();
    let res = api
        .client
        .post(format!("{}/api/cards/{}/rank", api.base_url, id))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 400);
}

#[tokio::test]
async fn delete_returns_409_when_gate_off_and_204_when_on() {
    let api = spawn_api().await;
    let id = mk(&api, "doomed").await["id"].as_i64().unwrap();

    let res = api
        .client
        .delete(format!("{}/api/cards/{}", api.base_url, id))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 409);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["error"]["code"], "delete_disabled");

    let res = api
        .client
        .patch(format!("{}/api/config", api.base_url))
        .json(&json!({ "enable_destructive_delete": true }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let cfg: Value = res.json().await.unwrap();
    assert_eq!(cfg["enable_destructive_delete"], true);

    let res = api
        .client
        .delete(format!("{}/api/cards/{}", api.base_url, id))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 204);

    let res = api
        .client
        .get(format!("{}/api/cards/{}", api.base_url, id))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);
}
