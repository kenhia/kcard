use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_extra::extract::QueryRejection as ExtraQueryRejection;
use kcard_core::CoreError;
use serde::Serialize;
use serde_json::Value;

/// Wire envelope from contracts/rest-api.openapi.yaml `Error` schema:
/// `{ "error": { "code": "...", "message": "...", "fields"?: {...} } }`.
#[derive(Debug, Serialize)]
struct ErrorEnvelope<'a> {
    error: ErrorBody<'a>,
}

#[derive(Debug, Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Value>,
}

pub struct ApiError(pub CoreError);

impl From<CoreError> for ApiError {
    fn from(e: CoreError) -> Self {
        ApiError(e)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(e: JsonRejection) -> Self {
        ApiError(CoreError::validation("body", e.body_text()))
    }
}

impl From<QueryRejection> for ApiError {
    fn from(e: QueryRejection) -> Self {
        ApiError(CoreError::validation("query", e.body_text()))
    }
}

impl From<ExtraQueryRejection> for ApiError {
    fn from(e: ExtraQueryRejection) -> Self {
        ApiError(CoreError::validation("query", e.to_string()))
    }
}

impl From<PathRejection> for ApiError {
    fn from(e: PathRejection) -> Self {
        ApiError(CoreError::validation("path", e.body_text()))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            CoreError::Validation { .. } => StatusCode::BAD_REQUEST,
            CoreError::NotFound => StatusCode::NOT_FOUND,
            CoreError::DeleteDisabled => StatusCode::CONFLICT,
            CoreError::Db(_) | CoreError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let code = self.0.error_code();
        let message = self.0.to_string();
        let fields = match &self.0 {
            CoreError::Validation { field, msg } => Some(serde_json::json!({ field: msg })),
            _ => None,
        };
        if matches!(self.0, CoreError::Db(_) | CoreError::Internal(_)) {
            tracing::error!(error = %self.0, "internal error");
        }
        (
            status,
            Json(ErrorEnvelope {
                error: ErrorBody {
                    code,
                    message,
                    fields,
                },
            }),
        )
            .into_response()
    }
}
