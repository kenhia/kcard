use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use kcard_core::{CardPatch, CardRepo, CardStatus, CoreError, ListFilter, NewCard, RankPlacement};
use serde::Deserialize;
use sqlx::PgPool;

use crate::error::ApiError;
use crate::extract::{Json, Path, Query};
use crate::AppState;

#[allow(dead_code)]
pub fn router() -> Router<AppState> {
    Router::new()
}

#[derive(Debug, Deserialize, Default)]
pub struct ListQuery {
    #[serde(default)]
    pub status: Option<Vec<CardStatus>>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub include_cut: Option<bool>,
    #[serde(default)]
    pub include_archived: Option<bool>,
}

impl From<ListQuery> for ListFilter {
    fn from(q: ListQuery) -> Self {
        ListFilter {
            status: q.status,
            project: q.project,
            category: q.category,
            tags: q.tags,
            q: q.q,
            include_cut: q.include_cut.unwrap_or(false),
            include_archived: q.include_archived.unwrap_or(false),
        }
    }
}

pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<kcard_core::Card>>, ApiError> {
    let cards = CardRepo::list(pool(&state), q.into()).await?;
    Ok(Json(cards))
}

pub async fn create(
    State(state): State<AppState>,
    Json(new): Json<NewCard>,
) -> Result<(StatusCode, Json<kcard_core::Card>), ApiError> {
    let card = CardRepo::create(pool(&state), new).await?;
    Ok((StatusCode::CREATED, Json(card)))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let card = CardRepo::get(pool(&state), id).await?;
    Ok(Json(card))
}

/// PUT — full replacement. Maps onto an `update()` with all fields set.
#[derive(Debug, Deserialize)]
pub struct CardReplace {
    pub title: String,
    pub status: CardStatus,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub description: String,
    pub archived: bool,
}

pub async fn replace(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<CardReplace>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let patch = CardPatch {
        title: Some(body.title),
        status: Some(body.status),
        project: Some(body.project),
        category: Some(body.category),
        tags: Some(body.tags),
        description: Some(body.description),
        archived: Some(body.archived),
    };
    let card = CardRepo::update(pool(&state), id, patch).await?;
    Ok(Json(card))
}

pub async fn patch(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(patch): Json<CardPatch>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let card = CardRepo::update(pool(&state), id, patch).await?;
    Ok(Json(card))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    CardRepo::delete(pool(&state), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn archive(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let card = CardRepo::archive(pool(&state), id).await?;
    Ok(Json(card))
}

pub async fn unarchive(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let card = CardRepo::unarchive(pool(&state), id).await?;
    Ok(Json(card))
}

#[derive(Debug, Deserialize)]
pub struct RankBody {
    #[serde(default)]
    pub before_id: Option<i64>,
    #[serde(default)]
    pub after_id: Option<i64>,
    #[serde(default)]
    pub to_top: bool,
}

pub async fn rank(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<RankBody>,
) -> Result<Json<kcard_core::Card>, ApiError> {
    let placement = match (body.to_top, body.before_id, body.after_id) {
        (true, None, None) => RankPlacement::ToTop,
        (false, Some(b), None) => RankPlacement::Before { other_id: b },
        (false, None, Some(a)) => RankPlacement::After { other_id: a },
        _ => {
            return Err(ApiError::from(CoreError::validation(
                "rank",
                "exactly one of `to_top`, `before_id`, `after_id` must be set",
            )));
        }
    };
    let card = CardRepo::reorder(pool(&state), id, placement).await?;
    Ok(Json(card))
}

fn pool(state: &AppState) -> &PgPool {
    let p: &Arc<PgPool> = &state.pool;
    p.as_ref()
}
