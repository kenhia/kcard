//! T031 — US2 contract tests: filters + metadata endpoints.

mod common;

use common::spawn_api;
use serde_json::{json, Value};

async fn seed(api: &common::ApiHarness) {
    let cards = [
        json!({ "title": "paper", "project": "research", "category": "paper", "tags": ["ml", "llm"], "description": "context here" }),
        json!({ "title": "groceries", "project": "home", "tags": ["errand"] }),
        json!({ "title": "deep dive", "project": "research", "tags": ["ml"] }),
    ];
    for c in cards {
        let res = api
            .client
            .post(format!("{}/api/cards", api.base_url))
            .json(&c)
            .send()
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            201,
            "seed failed: {}",
            res.text().await.unwrap()
        );
    }
}

#[tokio::test]
async fn list_with_project_filter_returns_200() {
    let api = spawn_api().await;
    seed(&api).await;
    let body: Value = api
        .client
        .get(format!("{}/api/cards?project=research", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let arr = body.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    for c in arr {
        assert_eq!(c["project"], "research");
    }
}

#[tokio::test]
async fn list_with_tags_uses_and_semantics() {
    let api = spawn_api().await;
    seed(&api).await;
    let body: Value = api
        .client
        .get(format!("{}/api/cards?tags=ml&tags=llm", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let arr = body.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["title"], "paper");
}

#[tokio::test]
async fn list_with_q_searches_title_and_description() {
    let api = spawn_api().await;
    seed(&api).await;

    let body: Value = api
        .client
        .get(format!("{}/api/cards?q=context", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(body.as_array().unwrap().len(), 1);

    let body: Value = api
        .client
        .get(format!("{}/api/cards?q=dive", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(body.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn metadata_endpoints_return_string_arrays() {
    let api = spawn_api().await;
    seed(&api).await;

    let projects: Value = api
        .client
        .get(format!("{}/api/projects", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let arr = projects.as_array().unwrap();
    for v in arr {
        assert!(v.is_string());
    }
    let names: Vec<&str> = arr.iter().map(|v| v.as_str().unwrap()).collect();
    assert!(names.contains(&"research"));
    assert!(names.contains(&"home"));

    let categories: Value = api
        .client
        .get(format!("{}/api/categories", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(categories.as_array().unwrap().iter().any(|v| v == "paper"));

    let tags: Value = api
        .client
        .get(format!("{}/api/tags", api.base_url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let tag_names: Vec<&str> = tags
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for t in ["ml", "llm", "errand"] {
        assert!(tag_names.contains(&t), "missing tag {t}");
    }
}
