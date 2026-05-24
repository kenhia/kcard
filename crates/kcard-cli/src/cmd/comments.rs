use anyhow::Result;
use clap::{Args, Subcommand};

use crate::client::Client;
use crate::output::{self, Format};

#[derive(Debug, Subcommand)]
pub enum CommentsCmd {
    /// List comments for a card (chronological order).
    List(CardIdArg),
    /// Add a comment to a card. Body comes from `--body`, `--body-file`, or stdin.
    Add(AddArgs),
    /// Edit a comment's body.
    Edit(EditArgs),
    /// Delete a comment (always allowed — not gated by FR-034).
    Delete(DeleteArgs),
}

#[derive(Debug, Args)]
pub struct CardIdArg {
    pub card_id: i64,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    pub card_id: i64,
    #[arg(long, conflicts_with = "body_file")]
    pub body: Option<String>,
    #[arg(long = "body-file")]
    pub body_file: Option<String>,
}

#[derive(Debug, Args)]
pub struct EditArgs {
    pub comment_id: i64,
    #[arg(long, conflicts_with = "body_file")]
    pub body: Option<String>,
    #[arg(long = "body-file")]
    pub body_file: Option<String>,
}

#[derive(Debug, Args)]
pub struct DeleteArgs {
    pub comment_id: i64,
    #[arg(long)]
    pub yes: bool,
}

pub fn run(client: &Client, fmt: Format, cmd: CommentsCmd) -> Result<()> {
    match cmd {
        CommentsCmd::List(CardIdArg { card_id }) => {
            let comments = crate::client::wrap(client.list_comments(card_id))?;
            output::print_comments_simple(&comments, fmt)
        }
        CommentsCmd::Add(a) => {
            let body = super::read_body(a.body.as_deref(), a.body_file.as_deref(), true)?;
            let c = crate::client::wrap(client.add_comment(a.card_id, body.trim_end()))?;
            output::print_comment(&c, fmt)
        }
        CommentsCmd::Edit(a) => {
            let body = super::read_body(a.body.as_deref(), a.body_file.as_deref(), true)?;
            let c = crate::client::wrap(client.edit_comment(a.comment_id, body.trim_end()))?;
            output::print_comment(&c, fmt)
        }
        CommentsCmd::Delete(a) => {
            if !a.yes {
                use std::io::Write;
                eprint!("Delete comment #{} — type 'yes' to confirm: ", a.comment_id);
                std::io::stderr().flush()?;
                let mut line = String::new();
                std::io::stdin().read_line(&mut line)?;
                if line.trim() != "yes" {
                    anyhow::bail!("aborted");
                }
            }
            crate::client::wrap(client.delete_comment(a.comment_id))?;
            Ok(())
        }
    }
}
