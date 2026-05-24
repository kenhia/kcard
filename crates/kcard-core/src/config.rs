use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SystemConfig {
    pub enable_destructive_delete: bool,
}

pub async fn read_config(pool: &PgPool) -> Result<SystemConfig, CoreError> {
    let row = sqlx::query("SELECT enable_destructive_delete FROM config WHERE singleton = TRUE")
        .fetch_one(pool)
        .await?;
    Ok(SystemConfig {
        enable_destructive_delete: row.try_get("enable_destructive_delete")?,
    })
}

pub async fn set_destructive_delete(
    pool: &PgPool,
    enabled: bool,
) -> Result<SystemConfig, CoreError> {
    sqlx::query("UPDATE config SET enable_destructive_delete = $1 WHERE singleton = TRUE")
        .bind(enabled)
        .execute(pool)
        .await?;
    Ok(SystemConfig {
        enable_destructive_delete: enabled,
    })
}
