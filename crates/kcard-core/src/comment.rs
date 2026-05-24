use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Comment {
    pub id: i64,
    pub card_id: i64,
    pub body: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Comment {
    /// FR-008: a comment is "edited" iff its `updated_at` is strictly
    /// greater than its `created_at` (no DB flag — UI-level convention).
    pub fn is_edited(&self) -> bool {
        self.updated_at > self.created_at
    }
}
