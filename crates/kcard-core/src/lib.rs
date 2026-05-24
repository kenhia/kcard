//! kcard-core — domain model, repositories, and database wiring.

pub mod card;
pub mod comment;
pub mod config;
pub mod error;
pub mod repo;

pub use card::{Card, CardPatch, CardStatus, ListFilter, NewCard, RankPlacement};
pub use comment::Comment;
pub use config::{read_config, set_destructive_delete, SystemConfig};
pub use error::CoreError;
pub use repo::{CardRepo, CommentRepo};

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

/// Connect to Postgres and run pending migrations.
pub async fn connect(database_url: &str) -> Result<PgPool, CoreError> {
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(database_url)
        .await?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| CoreError::Internal(format!("migration failed: {e}")))?;
    Ok(pool)
}
