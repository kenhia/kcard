use anyhow::Result;
use clap::{Args, Subcommand};
use serde_json::{json, Value};

use crate::client::{Client, ListFilter};
use crate::output::{self, Format};

#[derive(Debug, Subcommand)]
pub enum CardsCmd {
    /// List cards (filterable).
    List(ListArgs),
    /// Show a single card with its comments.
    Show(IdArg),
    /// Create a new card.
    Create(CreateArgs),
    /// Patch fields of an existing card.
    Edit(EditArgs),
    /// Move a card to a new status (auto-ranks to top of the column).
    Move(MoveArgs),
    /// Reorder a card within its column.
    Rank(RankArgs),
    /// Archive a card (hides from default views, preserves data).
    Archive(IdArg),
    /// Unarchive a card.
    Unarchive(IdArg),
    /// Hard-delete a card (gated by `config.enable_destructive_delete`).
    Delete(DeleteArgs),
}

#[derive(Debug, Args)]
pub struct ListArgs {
    #[arg(long)]
    pub status: Vec<String>,
    #[arg(long)]
    pub project: Option<String>,
    #[arg(long)]
    pub category: Option<String>,
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    #[arg(long)]
    pub include_cut: bool,
    #[arg(long)]
    pub include_archived: bool,
    #[arg(long)]
    pub search: Option<String>,
}

#[derive(Debug, Args)]
pub struct IdArg {
    pub id: i64,
}

#[derive(Debug, Args)]
pub struct CreateArgs {
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long)]
    pub project: Option<String>,
    #[arg(long)]
    pub category: Option<String>,
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    #[arg(long, conflicts_with = "description_file")]
    pub description: Option<String>,
    #[arg(long = "description-file")]
    pub description_file: Option<String>,
}

#[derive(Debug, Args)]
pub struct EditArgs {
    pub id: i64,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long)]
    pub project: Option<String>,
    #[arg(long)]
    pub category: Option<String>,
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    /// When set, replaces tags with an empty list.
    #[arg(long)]
    pub clear_tags: bool,
    #[arg(long = "description-file")]
    pub description_file: Option<String>,
    #[arg(long)]
    pub description: Option<String>,
}

#[derive(Debug, Args)]
pub struct MoveArgs {
    pub id: i64,
    #[arg(long)]
    pub status: String,
}

#[derive(Debug, Args)]
pub struct RankArgs {
    pub id: i64,
    #[arg(long, conflicts_with_all = ["before", "after"])]
    pub top: bool,
    #[arg(long, conflicts_with = "after")]
    pub before: Option<i64>,
    #[arg(long)]
    pub after: Option<i64>,
}

#[derive(Debug, Args)]
pub struct DeleteArgs {
    pub id: i64,
    /// Skip the interactive confirmation prompt.
    #[arg(long)]
    pub yes: bool,
}

pub fn run(client: &Client, fmt: Format, cmd: CardsCmd) -> Result<()> {
    match cmd {
        CardsCmd::List(a) => {
            let filter = ListFilter {
                status: a.status,
                project: a.project,
                category: a.category,
                tags: a.tags,
                q: a.search,
                include_cut: a.include_cut,
                include_archived: a.include_archived,
            };
            let cards = crate::client::wrap(client.list_cards(&filter))?;
            output::print_cards(&cards, fmt)
        }
        CardsCmd::Show(IdArg { id }) => {
            let card = crate::client::wrap(client.get_card(id))?;
            let comments = crate::client::wrap(client.list_comments(id))?;
            match fmt {
                Format::Json => {
                    let combined = json!({ "card": card, "comments": comments });
                    println!("{}", serde_json::to_string_pretty(&combined)?);
                    Ok(())
                }
                Format::Yaml => {
                    let combined = json!({ "card": card, "comments": comments });
                    print!("{}", serde_yaml::to_string(&combined)?);
                    Ok(())
                }
                Format::Table => {
                    output::print_card(&card, fmt)?;
                    println!();
                    output::print_comments(&card, &comments, fmt)
                }
            }
        }
        CardsCmd::Create(a) => {
            let mut body = serde_json::Map::new();
            body.insert("title".into(), Value::String(a.title));
            if let Some(s) = a.status {
                body.insert("status".into(), Value::String(s));
            }
            if let Some(p) = a.project {
                body.insert("project".into(), Value::String(p));
            }
            if let Some(c) = a.category {
                body.insert("category".into(), Value::String(c));
            }
            if !a.tags.is_empty() {
                body.insert("tags".into(), json!(a.tags));
            }
            if let Some(desc) =
                read_optional_text(a.description.as_deref(), a.description_file.as_deref())?
            {
                body.insert("description".into(), Value::String(desc));
            }
            let card = crate::client::wrap(client.create_card(Value::Object(body)))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Edit(a) => {
            let mut body = serde_json::Map::new();
            if let Some(t) = a.title {
                body.insert("title".into(), Value::String(t));
            }
            if let Some(s) = a.status {
                body.insert("status".into(), Value::String(s));
            }
            if let Some(p) = a.project {
                body.insert("project".into(), Value::String(p));
            }
            if let Some(c) = a.category {
                body.insert("category".into(), Value::String(c));
            }
            if a.clear_tags {
                body.insert("tags".into(), json!([]));
            } else if !a.tags.is_empty() {
                body.insert("tags".into(), json!(a.tags));
            }
            if let Some(desc) =
                read_optional_text(a.description.as_deref(), a.description_file.as_deref())?
            {
                body.insert("description".into(), Value::String(desc));
            }
            if body.is_empty() {
                anyhow::bail!("nothing to update — pass at least one --field");
            }
            let card = crate::client::wrap(client.patch_card(a.id, Value::Object(body)))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Move(a) => {
            let card = crate::client::wrap(client.patch_card(a.id, json!({ "status": a.status })))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Rank(a) => {
            let placement = if a.top {
                json!({ "to_top": true })
            } else if let Some(b) = a.before {
                json!({ "before_id": b })
            } else if let Some(b) = a.after {
                json!({ "after_id": b })
            } else {
                anyhow::bail!("--top, --before <id>, or --after <id> is required");
            };
            let card = crate::client::wrap(client.rank_card(a.id, placement))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Archive(IdArg { id }) => {
            let card = crate::client::wrap(client.archive_card(id))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Unarchive(IdArg { id }) => {
            let card = crate::client::wrap(client.unarchive_card(id))?;
            output::print_card(&card, fmt)
        }
        CardsCmd::Delete(a) => {
            if !a.yes {
                use std::io::Write;
                eprint!("Delete card #{} — type 'yes' to confirm: ", a.id);
                std::io::stderr().flush()?;
                let mut line = String::new();
                std::io::stdin().read_line(&mut line)?;
                if line.trim() != "yes" {
                    anyhow::bail!("aborted");
                }
            }
            crate::client::wrap(client.delete_card(a.id))?;
            Ok(())
        }
    }
}

fn read_optional_text(literal: Option<&str>, file: Option<&str>) -> Result<Option<String>> {
    match (literal, file) {
        (None, None) => Ok(None),
        _ => super::read_body(literal, file, false).map(Some),
    }
}
