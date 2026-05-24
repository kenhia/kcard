use axum::routing::{get, patch, post};
use axum::Router;

use crate::AppState;

pub mod cards;
pub mod comments;
pub mod config;
pub mod metadata;

pub fn api_router() -> Router<AppState> {
    Router::new()
        // cards
        .route("/cards", get(cards::list).post(cards::create))
        .route(
            "/cards/:id",
            get(cards::get)
                .put(cards::replace)
                .patch(cards::patch)
                .delete(cards::delete),
        )
        .route("/cards/:id/archive", post(cards::archive))
        .route("/cards/:id/unarchive", post(cards::unarchive))
        .route("/cards/:id/rank", post(cards::rank))
        // comments
        .route(
            "/cards/:id/comments",
            get(comments::list_for_card).post(comments::create),
        )
        .route(
            "/comments/:id",
            patch(comments::update).delete(comments::delete),
        )
        // metadata
        .route("/projects", get(metadata::projects))
        .route("/categories", get(metadata::categories))
        .route("/tags", get(metadata::tags))
        // config
        .route("/config", get(config::get).patch(config::patch))
}
