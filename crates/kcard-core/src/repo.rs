//! Repository layer — single source of truth for SQL.
//!
//! `CardRepo` and `CommentRepo` are thin namespaces around the
//! Postgres pool. Every interface (REST, CLI, MCP) goes through
//! these calls — Invariants I3–I7 from data-model.md live here.

use rust_decimal::Decimal;
use sqlx::{PgPool, Postgres, QueryBuilder, Row, Transaction};

use crate::card::{Card, CardPatch, CardStatus, ListFilter, NewCard, RankPlacement};
use crate::comment::Comment;
use crate::error::CoreError;

const CARD_COLUMNS: &str =
    "id, title, status, project, category, tags, description, archived, rank, created_at, updated_at";

pub struct CardRepo;

impl CardRepo {
    /// FR-001, FR-006. Validates non-empty title (after trim) and
    /// assigns a starting `rank` = `(min(rank in column) - 1.0)` so
    /// new cards land at the top of their column (Invariant I6).
    pub async fn create(pool: &PgPool, new: NewCard) -> Result<Card, CoreError> {
        let title = new.title.trim().to_string();
        if title.is_empty() {
            return Err(CoreError::validation("title", "must be non-empty"));
        }
        let status = new.status.unwrap_or(CardStatus::Backlog);
        let tags = new.tags.unwrap_or_default();
        for (i, t) in tags.iter().enumerate() {
            if t.trim().is_empty() {
                return Err(CoreError::validation(
                    format!("tags[{i}]"),
                    "must be non-empty",
                ));
            }
        }
        let description = new.description.unwrap_or_default();

        let row = sqlx::query(&format!(
            "INSERT INTO cards (title, status, project, category, tags, description, rank) \
             VALUES ($1, $2, $3, $4, $5, $6, \
               COALESCE((SELECT MIN(rank) FROM cards WHERE status = $2), 0) - 1.0) \
             RETURNING {CARD_COLUMNS}"
        ))
        .bind(&title)
        .bind(status)
        .bind(&new.project)
        .bind(&new.category)
        .bind(&tags)
        .bind(&description)
        .fetch_one(pool)
        .await?;

        row_to_card(&row)
    }

    pub async fn get(pool: &PgPool, id: i64) -> Result<Card, CoreError> {
        let row = sqlx::query(&format!("SELECT {CARD_COLUMNS} FROM cards WHERE id = $1"))
            .bind(id)
            .fetch_optional(pool)
            .await?
            .ok_or(CoreError::NotFound)?;
        row_to_card(&row)
    }

    pub async fn list(pool: &PgPool, filter: ListFilter) -> Result<Vec<Card>, CoreError> {
        let mut qb: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("SELECT {CARD_COLUMNS} FROM cards WHERE 1=1"));

        if !filter.include_cut {
            qb.push(" AND status <> 'Cut'");
        }
        if !filter.include_archived {
            qb.push(" AND archived = FALSE");
        }
        if let Some(statuses) = filter.status.as_ref().filter(|s| !s.is_empty()) {
            qb.push(" AND status = ANY(");
            qb.push_bind(statuses.clone());
            qb.push(")");
        }
        if let Some(p) = filter.project.as_ref().filter(|s| !s.is_empty()) {
            qb.push(" AND project = ");
            qb.push_bind(p.clone());
        }
        if let Some(c) = filter.category.as_ref().filter(|s| !s.is_empty()) {
            qb.push(" AND category = ");
            qb.push_bind(c.clone());
        }
        if let Some(tags) = filter.tags.as_ref().filter(|t| !t.is_empty()) {
            qb.push(" AND tags @> ");
            qb.push_bind(tags.clone());
        }
        if let Some(q) = filter.q.as_ref().filter(|s| !s.is_empty()) {
            // Escape LIKE metacharacters so the `q` parameter is treated
            // as a literal substring (FR-016 / T029 edge case).
            let escaped = q
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            qb.push(" AND (title ILIKE ");
            qb.push_bind(format!("%{escaped}%"));
            qb.push(" OR description ILIKE ");
            qb.push_bind(format!("%{escaped}%"));
            qb.push(")");
        }
        qb.push(" ORDER BY status, rank ASC, id ASC");

        let rows = qb.build().fetch_all(pool).await?;
        rows.iter().map(row_to_card).collect()
    }

    /// Status-only patch (drag-and-drop path). FR-032 / Invariant I6:
    /// the status change auto-ranks the card to the top of the new
    /// column in a single statement.
    pub async fn update_status(
        pool: &PgPool,
        id: i64,
        new_status: CardStatus,
    ) -> Result<Card, CoreError> {
        let row = sqlx::query(&format!(
            "UPDATE cards \
             SET status = $2, \
                 rank = COALESCE((SELECT MIN(rank) FROM cards WHERE status = $2 AND id <> $1), 0) - 1.0 \
             WHERE id = $1 \
             RETURNING {CARD_COLUMNS}"
        ))
        .bind(id)
        .bind(new_status)
        .fetch_optional(pool)
        .await?
        .ok_or(CoreError::NotFound)?;
        row_to_card(&row)
    }

    /// Apply a partial patch. If `status` changes, auto-ranks to top
    /// (Invariant I6).
    pub async fn update(pool: &PgPool, id: i64, patch: CardPatch) -> Result<Card, CoreError> {
        if let Some(t) = patch.title.as_ref() {
            if t.trim().is_empty() {
                return Err(CoreError::validation("title", "must be non-empty"));
            }
        }
        if let Some(tags) = patch.tags.as_ref() {
            for (i, t) in tags.iter().enumerate() {
                if t.trim().is_empty() {
                    return Err(CoreError::validation(
                        format!("tags[{i}]"),
                        "must be non-empty",
                    ));
                }
            }
        }

        let mut tx = pool.begin().await?;

        let current_status: CardStatus =
            sqlx::query("SELECT status FROM cards WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or(CoreError::NotFound)?
                .try_get("status")?;

        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new("UPDATE cards SET id = id");
        if let Some(title) = patch.title {
            qb.push(", title = ");
            qb.push_bind(title.trim().to_string());
        }
        if let Some(status) = patch.status {
            qb.push(", status = ");
            qb.push_bind(status);
            if status != current_status {
                // auto-rank to top of new column
                qb.push(", rank = COALESCE((SELECT MIN(rank) FROM cards WHERE status = ");
                qb.push_bind(status);
                qb.push(" AND id <> ");
                qb.push_bind(id);
                qb.push("), 0) - 1.0");
            }
        }
        if let Some(project) = patch.project {
            qb.push(", project = ");
            qb.push_bind(project);
        }
        if let Some(category) = patch.category {
            qb.push(", category = ");
            qb.push_bind(category);
        }
        if let Some(tags) = patch.tags {
            qb.push(", tags = ");
            qb.push_bind(tags);
        }
        if let Some(description) = patch.description {
            qb.push(", description = ");
            qb.push_bind(description);
        }
        if let Some(archived) = patch.archived {
            qb.push(", archived = ");
            qb.push_bind(archived);
        }
        qb.push(" WHERE id = ");
        qb.push_bind(id);
        qb.push(format!(" RETURNING {CARD_COLUMNS}"));

        let row = qb.build().fetch_one(&mut *tx).await?;
        let card = row_to_card(&row)?;
        tx.commit().await?;
        Ok(card)
    }

    /// Replace position within the same column (FR-033). Picks
    /// `(prev.rank + next.rank) / 2` for between-card placements;
    /// `min(rank) - 1.0` for ToTop.
    pub async fn reorder(
        pool: &PgPool,
        id: i64,
        placement: RankPlacement,
    ) -> Result<Card, CoreError> {
        let mut tx = pool.begin().await?;

        let row = sqlx::query("SELECT status FROM cards WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(CoreError::NotFound)?;
        let status: CardStatus = row.try_get("status")?;

        let new_rank: Decimal = match placement {
            RankPlacement::ToTop => {
                let row = sqlx::query(
                    "SELECT COALESCE(MIN(rank), 0) - 1.0 AS r FROM cards WHERE status = $1 AND id <> $2",
                )
                .bind(status)
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
                row.try_get("r")?
            }
            RankPlacement::Before { other_id } => {
                rank_neighbor(&mut tx, id, status, other_id, false).await?
            }
            RankPlacement::After { other_id } => {
                rank_neighbor(&mut tx, id, status, other_id, true).await?
            }
        };

        let row = sqlx::query(&format!(
            "UPDATE cards SET rank = $2 WHERE id = $1 RETURNING {CARD_COLUMNS}"
        ))
        .bind(id)
        .bind(new_rank)
        .fetch_one(&mut *tx)
        .await?;
        let card = row_to_card(&row)?;
        tx.commit().await?;
        Ok(card)
    }

    pub async fn archive(pool: &PgPool, id: i64) -> Result<Card, CoreError> {
        Self::set_archived(pool, id, true).await
    }

    pub async fn unarchive(pool: &PgPool, id: i64) -> Result<Card, CoreError> {
        Self::set_archived(pool, id, false).await
    }

    async fn set_archived(pool: &PgPool, id: i64, archived: bool) -> Result<Card, CoreError> {
        let row = sqlx::query(&format!(
            "UPDATE cards SET archived = $2 WHERE id = $1 RETURNING {CARD_COLUMNS}"
        ))
        .bind(id)
        .bind(archived)
        .fetch_optional(pool)
        .await?
        .ok_or(CoreError::NotFound)?;
        row_to_card(&row)
    }

    /// FR-034 / Invariant I5. Reads the live config row in the same
    /// transaction and aborts when the gate is off.
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), CoreError> {
        let mut tx = pool.begin().await?;
        let row =
            sqlx::query("SELECT enable_destructive_delete FROM config WHERE singleton = TRUE")
                .fetch_one(&mut *tx)
                .await?;
        let enabled: bool = row.try_get("enable_destructive_delete")?;
        if !enabled {
            return Err(CoreError::DeleteDisabled);
        }
        let result = sqlx::query("DELETE FROM cards WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if result.rows_affected() == 0 {
            return Err(CoreError::NotFound);
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_projects(pool: &PgPool) -> Result<Vec<String>, CoreError> {
        let rows = sqlx::query(
            "SELECT DISTINCT project FROM cards WHERE project IS NOT NULL ORDER BY project",
        )
        .fetch_all(pool)
        .await?;
        rows.iter()
            .map(|r| Ok(r.try_get::<String, _>("project")?))
            .collect()
    }

    pub async fn list_categories(pool: &PgPool) -> Result<Vec<String>, CoreError> {
        let rows = sqlx::query(
            "SELECT DISTINCT category FROM cards WHERE category IS NOT NULL ORDER BY category",
        )
        .fetch_all(pool)
        .await?;
        rows.iter()
            .map(|r| Ok(r.try_get::<String, _>("category")?))
            .collect()
    }

    pub async fn list_tags(pool: &PgPool) -> Result<Vec<String>, CoreError> {
        let rows = sqlx::query("SELECT DISTINCT unnest(tags) AS t FROM cards ORDER BY t")
            .fetch_all(pool)
            .await?;
        rows.iter()
            .map(|r| Ok(r.try_get::<String, _>("t")?))
            .collect()
    }
}

async fn rank_neighbor(
    tx: &mut Transaction<'_, Postgres>,
    moving_id: i64,
    status: CardStatus,
    other_id: i64,
    after: bool,
) -> Result<Decimal, CoreError> {
    let row = sqlx::query("SELECT rank, status FROM cards WHERE id = $1")
        .bind(other_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(CoreError::NotFound)?;
    let neighbor_rank: Decimal = row.try_get("rank")?;
    let neighbor_status: CardStatus = row.try_get("status")?;
    if neighbor_status != status {
        return Err(CoreError::validation(
            "other_id",
            "neighbor must be in the same column as the moving card",
        ));
    }

    let (lo_op, hi_op) = if after { (">", "<") } else { ("<", ">") };
    // After-mode: find min(rank) > neighbor.rank; Before-mode: find max(rank) < neighbor.rank.
    let adjacent_sql = if after {
        format!(
            "SELECT MIN(rank) AS r FROM cards \
             WHERE status = $1 AND id <> $2 AND rank {lo_op} $3"
        )
    } else {
        format!(
            "SELECT MAX(rank) AS r FROM cards \
             WHERE status = $1 AND id <> $2 AND rank {lo_op} $3"
        )
    };
    let row = sqlx::query(&adjacent_sql)
        .bind(status)
        .bind(moving_id)
        .bind(neighbor_rank)
        .fetch_one(&mut **tx)
        .await?;
    let adjacent: Option<Decimal> = row.try_get("r")?;

    let _ = hi_op; // silence unused (kept for clarity in branch above)
    let new_rank = match adjacent {
        Some(adj) => (neighbor_rank + adj) / Decimal::from(2),
        None => {
            if after {
                neighbor_rank + Decimal::from(1)
            } else {
                neighbor_rank - Decimal::from(1)
            }
        }
    };
    Ok(new_rank)
}

pub struct CommentRepo;

impl CommentRepo {
    pub async fn list_for_card(pool: &PgPool, card_id: i64) -> Result<Vec<Comment>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, card_id, body, created_at, updated_at \
             FROM comments WHERE card_id = $1 ORDER BY created_at ASC, id ASC",
        )
        .bind(card_id)
        .fetch_all(pool)
        .await?;
        rows.iter().map(row_to_comment).collect()
    }

    pub async fn create(pool: &PgPool, card_id: i64, body: &str) -> Result<Comment, CoreError> {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            return Err(CoreError::validation("body", "must be non-empty"));
        }
        // Verify the parent card exists for a clean 404 instead of an opaque FK error.
        let exists = sqlx::query("SELECT 1 AS x FROM cards WHERE id = $1")
            .bind(card_id)
            .fetch_optional(pool)
            .await?
            .is_some();
        if !exists {
            return Err(CoreError::NotFound);
        }

        let row = sqlx::query(
            "INSERT INTO comments (card_id, body) VALUES ($1, $2) \
             RETURNING id, card_id, body, created_at, updated_at",
        )
        .bind(card_id)
        .bind(trimmed)
        .fetch_one(pool)
        .await?;
        row_to_comment(&row)
    }

    pub async fn update(pool: &PgPool, id: i64, body: &str) -> Result<Comment, CoreError> {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            return Err(CoreError::validation("body", "must be non-empty"));
        }
        let row = sqlx::query(
            "UPDATE comments SET body = $2 WHERE id = $1 \
             RETURNING id, card_id, body, created_at, updated_at",
        )
        .bind(id)
        .bind(trimmed)
        .fetch_optional(pool)
        .await?
        .ok_or(CoreError::NotFound)?;
        row_to_comment(&row)
    }

    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), CoreError> {
        let result = sqlx::query("DELETE FROM comments WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(CoreError::NotFound);
        }
        Ok(())
    }
}

fn row_to_card(row: &sqlx::postgres::PgRow) -> Result<Card, CoreError> {
    Ok(Card {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        status: row.try_get("status")?,
        project: row.try_get("project")?,
        category: row.try_get("category")?,
        tags: row.try_get("tags")?,
        description: row.try_get("description")?,
        archived: row.try_get("archived")?,
        rank: row.try_get("rank")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

fn row_to_comment(row: &sqlx::postgres::PgRow) -> Result<Comment, CoreError> {
    Ok(Comment {
        id: row.try_get("id")?,
        card_id: row.try_get("card_id")?,
        body: row.try_get("body")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}
