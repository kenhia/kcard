//! Typed blocking HTTP client over the kcard REST surface.
//!
//! Mirrors the OpenAPI contract; the CLI does no business logic.

use anyhow::{anyhow, Context, Result};
use reqwest::blocking::{Client as HttpClient, Response};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: i64,
    pub title: String,
    pub status: String,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub archived: bool,
    pub rank: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: i64,
    pub card_id: i64,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub enable_destructive_delete: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ListFilter {
    pub status: Vec<String>,
    pub project: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub q: Option<String>,
    pub include_cut: bool,
    pub include_archived: bool,
}

/// Errors that map to CLI exit codes per [contracts/cli.md].
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found")]
    NotFound,
    #[error("destructive deletion disabled: enable via `kcard config set enable-destructive-delete true`")]
    DeleteDisabled,
    #[error("server returned {status}: {body}")]
    Server { status: StatusCode, body: String },
    #[error(transparent)]
    Transport(#[from] reqwest::Error),
}

impl ApiError {
    /// Exit code per the CLI contract.
    pub fn exit_code(&self) -> i32 {
        match self {
            ApiError::Validation(_) => 3,
            ApiError::NotFound => 4,
            ApiError::DeleteDisabled => 5,
            _ => 1,
        }
    }
}

pub struct Client {
    http: HttpClient,
    base: String,
}

impl Client {
    pub fn new(base_url: impl Into<String>) -> Result<Self> {
        let http = HttpClient::builder()
            .user_agent(concat!("kcard-cli/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("building reqwest client")?;
        Ok(Self {
            http,
            base: base_url.into().trim_end_matches('/').to_string(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn check(res: Response) -> std::result::Result<Response, ApiError> {
        let status = res.status();
        if status.is_success() {
            return Ok(res);
        }
        let body = res.text().unwrap_or_default();
        let code = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| v.get("error")?.get("code")?.as_str().map(|s| s.to_string()));
        match (status, code.as_deref()) {
            (StatusCode::NOT_FOUND, _) => Err(ApiError::NotFound),
            (StatusCode::BAD_REQUEST, _) => Err(ApiError::Validation(body)),
            (StatusCode::CONFLICT, Some("delete_disabled")) => Err(ApiError::DeleteDisabled),
            _ => Err(ApiError::Server { status, body }),
        }
    }

    pub fn list_cards(&self, f: &ListFilter) -> std::result::Result<Vec<Card>, ApiError> {
        let mut req = self.http.get(self.url("/api/cards"));
        let mut q: Vec<(&str, String)> = Vec::new();
        for s in &f.status {
            q.push(("status", s.clone()));
        }
        for t in &f.tags {
            q.push(("tags", t.clone()));
        }
        if let Some(p) = &f.project {
            q.push(("project", p.clone()));
        }
        if let Some(c) = &f.category {
            q.push(("category", c.clone()));
        }
        if let Some(s) = &f.q {
            q.push(("q", s.clone()));
        }
        if f.include_cut {
            q.push(("include_cut", "true".into()));
        }
        if f.include_archived {
            q.push(("include_archived", "true".into()));
        }
        req = req.query(&q);
        let res = Self::check(req.send()?)?;
        Ok(res.json()?)
    }

    pub fn get_card(&self, id: i64) -> std::result::Result<Card, ApiError> {
        let res = Self::check(
            self.http
                .get(self.url(&format!("/api/cards/{id}")))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn create_card(&self, body: Value) -> std::result::Result<Card, ApiError> {
        let res = Self::check(self.http.post(self.url("/api/cards")).json(&body).send()?)?;
        Ok(res.json()?)
    }

    pub fn patch_card(&self, id: i64, body: Value) -> std::result::Result<Card, ApiError> {
        let res = Self::check(
            self.http
                .patch(self.url(&format!("/api/cards/{id}")))
                .json(&body)
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn rank_card(&self, id: i64, placement: Value) -> std::result::Result<Card, ApiError> {
        let res = Self::check(
            self.http
                .post(self.url(&format!("/api/cards/{id}/rank")))
                .json(&placement)
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn archive_card(&self, id: i64) -> std::result::Result<Card, ApiError> {
        let res = Self::check(
            self.http
                .post(self.url(&format!("/api/cards/{id}/archive")))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn unarchive_card(&self, id: i64) -> std::result::Result<Card, ApiError> {
        let res = Self::check(
            self.http
                .post(self.url(&format!("/api/cards/{id}/unarchive")))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn delete_card(&self, id: i64) -> std::result::Result<(), ApiError> {
        Self::check(
            self.http
                .delete(self.url(&format!("/api/cards/{id}")))
                .send()?,
        )?;
        Ok(())
    }

    pub fn list_comments(&self, card_id: i64) -> std::result::Result<Vec<Comment>, ApiError> {
        let res = Self::check(
            self.http
                .get(self.url(&format!("/api/cards/{card_id}/comments")))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn add_comment(&self, card_id: i64, body: &str) -> std::result::Result<Comment, ApiError> {
        let res = Self::check(
            self.http
                .post(self.url(&format!("/api/cards/{card_id}/comments")))
                .json(&json!({ "body": body }))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn edit_comment(&self, id: i64, body: &str) -> std::result::Result<Comment, ApiError> {
        let res = Self::check(
            self.http
                .patch(self.url(&format!("/api/comments/{id}")))
                .json(&json!({ "body": body }))
                .send()?,
        )?;
        Ok(res.json()?)
    }

    pub fn delete_comment(&self, id: i64) -> std::result::Result<(), ApiError> {
        Self::check(
            self.http
                .delete(self.url(&format!("/api/comments/{id}")))
                .send()?,
        )?;
        Ok(())
    }

    pub fn list_projects(&self) -> std::result::Result<Vec<String>, ApiError> {
        Ok(Self::check(self.http.get(self.url("/api/projects")).send()?)?.json()?)
    }

    pub fn list_categories(&self) -> std::result::Result<Vec<String>, ApiError> {
        Ok(Self::check(self.http.get(self.url("/api/categories")).send()?)?.json()?)
    }

    pub fn list_tags(&self) -> std::result::Result<Vec<String>, ApiError> {
        Ok(Self::check(self.http.get(self.url("/api/tags")).send()?)?.json()?)
    }

    pub fn get_config(&self) -> std::result::Result<Config, ApiError> {
        Ok(Self::check(self.http.get(self.url("/api/config")).send()?)?.json()?)
    }

    pub fn patch_config(&self, body: Value) -> std::result::Result<Config, ApiError> {
        Ok(Self::check(
            self.http
                .patch(self.url("/api/config"))
                .json(&body)
                .send()?,
        )?
        .json()?)
    }
}

/// Helper for shell-friendly error conversion at the top level.
pub fn wrap<T>(r: std::result::Result<T, ApiError>) -> Result<T> {
    r.map_err(|e| anyhow!(e))
}
