use axum::extract::State;
use axum::http::StatusCode;
use kcard_core::{Comment, CommentRepo};
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;

use crate::error::ApiError;
use crate::extract::{Json, Path};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct CommentBody {
    pub body: String,
}

pub async fn list_for_card(
    State(state): State<AppState>,
    Path(card_id): Path<i64>,
) -> Result<Json<Vec<Comment>>, ApiError> {
    let comments = CommentRepo::list_for_card(pool(&state), card_id).await?;
    Ok(Json(comments))
}

pub async fn create(
    State(state): State<AppState>,
    Path(card_id): Path<i64>,
    Json(body): Json<CommentBody>,
) -> Result<(StatusCode, Json<Comment>), ApiError> {
    let comment = CommentRepo::create(pool(&state), card_id, &body.body).await?;
    Ok((StatusCode::CREATED, Json(comment)))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<CommentBody>,
) -> Result<Json<Comment>, ApiError> {
    let comment = CommentRepo::update(pool(&state), id, &body.body).await?;
    Ok(Json(comment))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    CommentRepo::delete(pool(&state), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn pool(state: &AppState) -> &PgPool {
    let p: &Arc<PgPool> = &state.pool;
    p.as_ref()
}
