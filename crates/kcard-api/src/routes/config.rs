use axum::extract::State;
use kcard_core::{read_config, set_destructive_delete, SystemConfig};
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;

use crate::error::ApiError;
use crate::extract::Json;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ConfigPatch {
    #[serde(default)]
    pub enable_destructive_delete: Option<bool>,
}

pub async fn get(State(state): State<AppState>) -> Result<Json<SystemConfig>, ApiError> {
    Ok(Json(read_config(pool(&state)).await?))
}

pub async fn patch(
    State(state): State<AppState>,
    Json(body): Json<ConfigPatch>,
) -> Result<Json<SystemConfig>, ApiError> {
    let cfg = if let Some(enabled) = body.enable_destructive_delete {
        set_destructive_delete(pool(&state), enabled).await?
    } else {
        read_config(pool(&state)).await?
    };
    Ok(Json(cfg))
}

fn pool(state: &AppState) -> &PgPool {
    let p: &Arc<PgPool> = &state.pool;
    p.as_ref()
}
