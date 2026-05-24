use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

/// Canonical Kanban column order (FR-014). Matches the Postgres
/// `card_status` enum element order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "card_status", rename_all = "PascalCase")]
pub enum CardStatus {
    Backlog,
    Research,
    OnDeck,
    Active,
    Done,
    Cut,
}

impl CardStatus {
    pub const ALL: [CardStatus; 6] = [
        CardStatus::Backlog,
        CardStatus::Research,
        CardStatus::OnDeck,
        CardStatus::Active,
        CardStatus::Done,
        CardStatus::Cut,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            CardStatus::Backlog => "Backlog",
            CardStatus::Research => "Research",
            CardStatus::OnDeck => "OnDeck",
            CardStatus::Active => "Active",
            CardStatus::Done => "Done",
            CardStatus::Cut => "Cut",
        }
    }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Card {
    pub id: i64,
    pub title: String,
    pub status: CardStatus,
    pub project: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub description: String,
    pub archived: bool,
    pub rank: Decimal,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Input for creating a new card. Title is the only required field;
/// callers may provide any subset of optional fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NewCard {
    pub title: String,
    #[serde(default)]
    pub status: Option<CardStatus>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Patch struct for partial updates. `None` means "leave alone";
/// `Some(value)` means "set to value". Use `Option<Option<String>>`
/// to distinguish "clear field" (`Some(None)`) from "unchanged"
/// (`None`) for nullable text columns.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CardPatch {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<CardStatus>,
    #[serde(default)]
    pub project: Option<Option<String>>,
    #[serde(default)]
    pub category: Option<Option<String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub archived: Option<bool>,
}

/// Filter for `list_cards`. All fields default to "no constraint".
#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    pub status: Option<Vec<CardStatus>>,
    pub project: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub q: Option<String>,
    pub include_cut: bool,
    pub include_archived: bool,
}

/// Where to place a card within its column when reordering (FR-033).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum RankPlacement {
    ToTop,
    Before { other_id: i64 },
    After { other_id: i64 },
}
