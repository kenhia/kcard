use thiserror::Error;

/// Domain error type. `error_code()` returns the stable wire
/// identifiers documented in contracts/rest-api.openapi.yaml `Error`
/// schema and contracts/mcp-tools.json error variants.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("validation failed: {field}: {msg}")]
    Validation { field: String, msg: String },

    #[error("not found")]
    NotFound,

    #[error("destructive delete is disabled")]
    DeleteDisabled,

    #[error(transparent)]
    Db(#[from] sqlx::Error),

    #[error("internal error: {0}")]
    Internal(String),
}

impl CoreError {
    pub fn error_code(&self) -> &'static str {
        match self {
            CoreError::Validation { .. } => "validation_error",
            CoreError::NotFound => "not_found",
            CoreError::DeleteDisabled => "delete_disabled",
            CoreError::Db(_) | CoreError::Internal(_) => "internal",
        }
    }

    pub fn validation(field: impl Into<String>, msg: impl Into<String>) -> Self {
        CoreError::Validation {
            field: field.into(),
            msg: msg.into(),
        }
    }
}
