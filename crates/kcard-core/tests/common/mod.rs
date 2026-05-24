//! Shared test harness for kcard-core integration tests.
//!
//! Each test gets its own ephemeral Postgres 16 container via
//! testcontainers, with migrations applied on startup.

use kcard_core::connect;
use sqlx::PgPool;
use testcontainers::runners::AsyncRunner;
use testcontainers::ContainerAsync;
use testcontainers_modules::postgres::Postgres;

pub struct TestDb {
    pub pool: PgPool,
    _container: ContainerAsync<Postgres>,
}

pub async fn pg_pool() -> TestDb {
    let container = Postgres::default()
        .start()
        .await
        .expect("failed to start postgres container");
    let host_port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("failed to get host port");
    let url = format!("postgres://postgres:postgres@127.0.0.1:{host_port}/postgres");
    let pool = connect(&url).await.expect("connect + migrate failed");
    TestDb {
        pool,
        _container: container,
    }
}
