use axum::extract::State;
use kcard_core::CardRepo;
use sqlx::PgPool;
use std::sync::Arc;

use crate::error::ApiError;
use crate::extract::Json;
use crate::AppState;

pub async fn projects(State(state): State<AppState>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(CardRepo::list_projects(pool(&state)).await?))
}

pub async fn categories(State(state): State<AppState>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(CardRepo::list_categories(pool(&state)).await?))
}

pub async fn tags(State(state): State<AppState>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(CardRepo::list_tags(pool(&state)).await?))
}

fn pool(state: &AppState) -> &PgPool {
    let p: &Arc<PgPool> = &state.pool;
    p.as_ref()
}
