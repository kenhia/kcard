//! MCP tool implementations backed by `kcard-core` repos.
//!
//! Schemas are kept in sync with `specs/001-card-management/contracts/mcp-tools.json`.

use kcard_core::{CardPatch, CardRepo, CardStatus, CommentRepo, CoreError, ListFilter, NewCard};
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParam, CallToolResult, Content, ErrorData, Implementation, JsonObject,
    ListToolsResult, PaginatedRequestParam, ProtocolVersion, ServerCapabilities, ServerInfo, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;

#[derive(Clone)]
pub struct KcardServer {
    pub pool: PgPool,
}

impl KcardServer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Render the 14-tool descriptor list directly from the contract shape.
fn tools() -> Vec<Tool> {
    let card_status = json!({
        "type": "string",
        "enum": ["Backlog","Research","OnDeck","Active","Done","Cut"]
    });
    let card_schema = obj(json!({
        "type": "object",
        "properties": {
            "id": {"type":"integer","format":"int64"},
            "title": {"type":"string"},
            "status": card_status,
            "project": {"type":["string","null"]},
            "category": {"type":["string","null"]},
            "tags": {"type":"array","items":{"type":"string"}},
            "description": {"type":"string"},
            "archived": {"type":"boolean"},
            "rank": {"type":"number"},
            "created_at": {"type":"string","format":"date-time"},
            "updated_at": {"type":"string","format":"date-time"}
        }
    }));
    let _ = card_schema;

    vec![
        tool("list_cards", "List cards with optional filters. Default excludes archived and Cut cards (FR-013).", json!({
            "type":"object","additionalProperties":false,
            "properties":{
                "status":{"type":"array","items":card_status.clone()},
                "project":{"type":"string"},
                "category":{"type":"string"},
                "tags":{"type":"array","items":{"type":"string","minLength":1}},
                "include_cut":{"type":"boolean","default":false},
                "include_archived":{"type":"boolean","default":false}
            }
        })),
        tool("search_cards", "Case-insensitive substring search over title + description (FR-011).", json!({
            "type":"object","additionalProperties":false,
            "required":["q"],
            "properties":{
                "q":{"type":"string","minLength":1},
                "include_cut":{"type":"boolean","default":false},
                "include_archived":{"type":"boolean","default":false}
            }
        })),
        tool("get_card", "Fetch a single card by id, including its comments.", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{"id":{"type":"integer","format":"int64"}}
        })),
        tool("create_card", "Create a card. New cards land at the top of their (default Backlog) column (FR-031).", json!({
            "type":"object","additionalProperties":false,
            "required":["title"],
            "properties":{
                "title":{"type":"string","minLength":1},
                "status": card_status.clone(),
                "project":{"type":["string","null"]},
                "category":{"type":["string","null"]},
                "tags":{"type":"array","items":{"type":"string","minLength":1}},
                "description":{"type":"string"}
            }
        })),
        tool("update_card", "Partially update a card. A status change auto-ranks to the top of the new column (FR-032).", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{
                "id":{"type":"integer","format":"int64"},
                "title":{"type":"string","minLength":1},
                "status": card_status.clone(),
                "project":{"type":["string","null"]},
                "category":{"type":["string","null"]},
                "tags":{"type":"array","items":{"type":"string","minLength":1}},
                "description":{"type":"string"},
                "archived":{"type":"boolean"}
            }
        })),
        tool("delete_card", "Hard delete a card and its comments. Gated by config.enable_destructive_delete; returns error code 'delete_disabled' when off (FR-034).", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{"id":{"type":"integer","format":"int64"}}
        })),
        tool("archive_card", "Set archived=true. Idempotent.", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{"id":{"type":"integer","format":"int64"}}
        })),
        tool("unarchive_card", "Set archived=false. Idempotent.", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{"id":{"type":"integer","format":"int64"}}
        })),
        tool("add_comment", "Append a comment to a card.", json!({
            "type":"object","additionalProperties":false,
            "required":["card_id","body"],
            "properties":{
                "card_id":{"type":"integer","format":"int64"},
                "body":{"type":"string","minLength":1}
            }
        })),
        tool("update_comment", "Edit an existing comment. updated_at advances; the UI surfaces this as 'edited' (FR-007/FR-008).", json!({
            "type":"object","additionalProperties":false,
            "required":["id","body"],
            "properties":{
                "id":{"type":"integer","format":"int64"},
                "body":{"type":"string","minLength":1}
            }
        })),
        tool("delete_comment", "Delete a single comment (not gated).", json!({
            "type":"object","additionalProperties":false,
            "required":["id"],
            "properties":{"id":{"type":"integer","format":"int64"}}
        })),
        tool("list_projects", "Distinct project values across all cards.", json!({
            "type":"object","additionalProperties":false
        })),
        tool("list_categories", "Distinct category values.", json!({
            "type":"object","additionalProperties":false
        })),
        tool("list_tags", "Distinct tags across all cards.", json!({
            "type":"object","additionalProperties":false
        })),
    ]
}

fn tool(name: &'static str, desc: &'static str, schema: Value) -> Tool {
    Tool::new(name, desc, obj(schema))
}

fn obj(v: Value) -> JsonObject {
    match v {
        Value::Object(m) => m,
        _ => panic!("tool schema must be an object"),
    }
}

/// Translate `CoreError` into a structured tool error payload per the contract.
fn err_payload(err: &CoreError) -> Value {
    json!({
        "code": err.error_code(),
        "message": err.to_string(),
    })
}

fn to_error_result(err: CoreError) -> CallToolResult {
    let payload = err_payload(&err);
    CallToolResult::error(vec![
        Content::json(payload).expect("serialize error payload")
    ])
}

fn ok_json(v: Value) -> Result<CallToolResult, ErrorData> {
    let c = Content::json(v)
        .map_err(|e| ErrorData::internal_error(format!("failed to encode response: {e}"), None))?;
    Ok(CallToolResult::success(vec![c]))
}

fn parse_args<T: serde::de::DeserializeOwned>(args: Option<JsonObject>) -> Result<T, ErrorData> {
    let v = Value::Object(args.unwrap_or_default());
    serde_json::from_value(v)
        .map_err(|e| ErrorData::invalid_params(format!("invalid arguments: {e}"), None))
}

// --- Argument shapes -------------------------------------------------------

#[derive(Debug, Deserialize, Default)]
struct ListCardsArgs {
    #[serde(default)]
    status: Option<Vec<CardStatus>>,
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    include_cut: bool,
    #[serde(default)]
    include_archived: bool,
}

#[derive(Debug, Deserialize)]
struct SearchCardsArgs {
    q: String,
    #[serde(default)]
    include_cut: bool,
    #[serde(default)]
    include_archived: bool,
}

#[derive(Debug, Deserialize)]
struct IdArgs {
    id: i64,
}

#[derive(Debug, Deserialize)]
struct UpdateCardArgs {
    id: i64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    status: Option<CardStatus>,
    #[serde(default, deserialize_with = "deser_nullable")]
    project: Option<Option<String>>,
    #[serde(default, deserialize_with = "deser_nullable")]
    category: Option<Option<String>>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    archived: Option<bool>,
}

fn deser_nullable<'de, D>(d: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Treat an explicit JSON `null` as Some(None); a missing key falls
    // through to the field default of `None`.
    Option::<String>::deserialize(d).map(Some)
}

#[derive(Debug, Deserialize)]
struct CommentAddArgs {
    card_id: i64,
    body: String,
}

#[derive(Debug, Deserialize)]
struct CommentEditArgs {
    id: i64,
    body: String,
}

// --- Tool dispatch --------------------------------------------------------

impl KcardServer {
    async fn call(
        &self,
        name: &str,
        args: Option<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        match name {
            "list_cards" => {
                let a: ListCardsArgs = parse_args(args)?;
                let filter = ListFilter {
                    status: a.status,
                    project: a.project,
                    category: a.category,
                    tags: a.tags,
                    q: None,
                    include_cut: a.include_cut,
                    include_archived: a.include_archived,
                };
                match CardRepo::list(&self.pool, filter).await {
                    Ok(cards) => ok_json(serde_json::to_value(cards).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "search_cards" => {
                let a: SearchCardsArgs = parse_args(args)?;
                let filter = ListFilter {
                    status: None,
                    project: None,
                    category: None,
                    tags: None,
                    q: Some(a.q),
                    include_cut: a.include_cut,
                    include_archived: a.include_archived,
                };
                match CardRepo::list(&self.pool, filter).await {
                    Ok(cards) => ok_json(serde_json::to_value(cards).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "get_card" => {
                let a: IdArgs = parse_args(args)?;
                let card = match CardRepo::get(&self.pool, a.id).await {
                    Ok(c) => c,
                    Err(e) => return Ok(to_error_result(e)),
                };
                let comments = match CommentRepo::list_for_card(&self.pool, a.id).await {
                    Ok(v) => v,
                    Err(e) => return Ok(to_error_result(e)),
                };
                ok_json(json!({
                    "card": card,
                    "comments": comments,
                }))
            }
            "create_card" => {
                let new: NewCard = parse_args(args)?;
                match CardRepo::create(&self.pool, new).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "update_card" => {
                let a: UpdateCardArgs = parse_args(args)?;
                let patch = CardPatch {
                    title: a.title,
                    status: a.status,
                    project: a.project,
                    category: a.category,
                    tags: a.tags,
                    description: a.description,
                    archived: a.archived,
                };
                match CardRepo::update(&self.pool, a.id, patch).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "delete_card" => {
                let a: IdArgs = parse_args(args)?;
                match CardRepo::delete(&self.pool, a.id).await {
                    Ok(()) => ok_json(json!({ "deleted": true })),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "archive_card" => {
                let a: IdArgs = parse_args(args)?;
                match CardRepo::archive(&self.pool, a.id).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "unarchive_card" => {
                let a: IdArgs = parse_args(args)?;
                match CardRepo::unarchive(&self.pool, a.id).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "add_comment" => {
                let a: CommentAddArgs = parse_args(args)?;
                match CommentRepo::create(&self.pool, a.card_id, &a.body).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "update_comment" => {
                let a: CommentEditArgs = parse_args(args)?;
                match CommentRepo::update(&self.pool, a.id, &a.body).await {
                    Ok(c) => ok_json(serde_json::to_value(c).unwrap()),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "delete_comment" => {
                let a: IdArgs = parse_args(args)?;
                match CommentRepo::delete(&self.pool, a.id).await {
                    Ok(()) => ok_json(json!({ "deleted": true })),
                    Err(e) => Ok(to_error_result(e)),
                }
            }
            "list_projects" => match CardRepo::list_projects(&self.pool).await {
                Ok(v) => ok_json(serde_json::to_value(v).unwrap()),
                Err(e) => Ok(to_error_result(e)),
            },
            "list_categories" => match CardRepo::list_categories(&self.pool).await {
                Ok(v) => ok_json(serde_json::to_value(v).unwrap()),
                Err(e) => Ok(to_error_result(e)),
            },
            "list_tags" => match CardRepo::list_tags(&self.pool).await {
                Ok(v) => ok_json(serde_json::to_value(v).unwrap()),
                Err(e) => Ok(to_error_result(e)),
            },
            other => Err(ErrorData::invalid_params(
                format!("unknown tool: {other}"),
                None,
            )),
        }
    }
}

impl ServerHandler for KcardServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::default(),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "kcard-mcp".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            instructions: Some(
                "kcard MCP server — single-user Kanban backed by Postgres. \
                 See contracts/mcp-tools.json for tool schemas."
                    .into(),
            ),
        }
    }

    async fn list_tools(
        &self,
        _request: PaginatedRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tools(),
            next_cursor: None,
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        self.call(&request.name, request.arguments).await
    }
}
