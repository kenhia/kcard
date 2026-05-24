//! Phase 2 foundational smoke test: containers spin, migrations
//! apply clean, and the config singleton is seeded.

mod common;

use common::pg_pool;
use kcard_core::read_config;

#[tokio::test]
async fn migrations_run_and_config_is_seeded() {
    let db = pg_pool().await;
    let cfg = read_config(&db.pool).await.expect("read config");
    assert!(!cfg.enable_destructive_delete);
}
