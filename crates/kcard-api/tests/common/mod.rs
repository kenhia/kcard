//! Shared harness for kcard-api contract tests: bring up a fresh
//! Postgres testcontainer, run migrations, bind the app to a random
//! port, and hand back a `reqwest` base URL.

#![allow(dead_code)]

use std::sync::Arc;

use kcard_api::{build_router, AppState};
use kcard_core::connect;
use testcontainers::runners::AsyncRunner;
use testcontainers::ContainerAsync;
use testcontainers_modules::postgres::Postgres;

pub struct ApiHarness {
    pub base_url: String,
    pub client: reqwest::Client,
    _container: ContainerAsync<Postgres>,
    _server: tokio::task::JoinHandle<()>,
}

pub async fn spawn_api() -> ApiHarness {
    let container = Postgres::default().start().await.expect("start pg");
    let port = container.get_host_port_ipv4(5432).await.expect("host port");
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");

    let pool = connect(&url).await.expect("connect+migrate");
    let state = AppState {
        pool: Arc::new(pool),
    };
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("local addr");
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    ApiHarness {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
        _container: container,
        _server: server,
    }
}
