//! Output formatting: table (TTY default), JSON (pipe default), YAML.
//! `NO_COLOR` is honored uniformly per the CLI contract.

use anyhow::Result;
use comfy_table::{presets::UTF8_FULL, Cell, ContentArrangement, Table};
use serde::Serialize;
use std::io::{self, Write};

use crate::client::{Card, Comment, Config};

/// User-visible output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Table,
    Json,
    Yaml,
}

/// When to use ANSI color in output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ColorWhen {
    Always,
    Auto,
    Never,
}

/// Resolve the effective output format.
///
/// Precedence:
/// 1. Explicit `--format` flag (always wins, including over pipe).
/// 2. `KCARD_FORMAT` env.
/// 3. TTY auto: stdout-is-tty → `Table`, otherwise → `Json` (FR-022).
pub fn resolve_format(explicit: Option<Format>, env: Option<&str>, stdout_is_tty: bool) -> Format {
    if let Some(f) = explicit {
        return f;
    }
    if let Some(s) = env {
        match s.to_ascii_lowercase().as_str() {
            "table" => return Format::Table,
            "json" => return Format::Json,
            "yaml" | "yml" => return Format::Yaml,
            _ => {}
        }
    }
    if stdout_is_tty {
        Format::Table
    } else {
        Format::Json
    }
}

/// Resolve whether to use color, honoring `NO_COLOR`.
pub fn resolve_color(when: ColorWhen, no_color_env: bool, stdout_is_tty: bool) -> bool {
    if no_color_env {
        return false;
    }
    match when {
        ColorWhen::Always => true,
        ColorWhen::Never => false,
        ColorWhen::Auto => stdout_is_tty,
    }
}

fn emit_json<T: Serialize + ?Sized>(v: &T) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, v)?;
    writeln!(out)?;
    Ok(())
}

fn emit_yaml<T: Serialize + ?Sized>(v: &T) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_yaml::to_writer(&mut out, v)?;
    Ok(())
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

fn render_cards_table(cards: &[Card]) -> Table {
    let mut t = Table::new();
    t.load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);
    t.set_header(vec!["ID", "STATUS", "TITLE", "PROJECT", "TAGS", "UPDATED"]);
    for c in cards {
        t.add_row(vec![
            Cell::new(c.id),
            Cell::new(&c.status),
            Cell::new(truncate(&c.title, 60)),
            Cell::new(c.project.as_deref().unwrap_or("")),
            Cell::new(c.tags.join(",")),
            Cell::new(&c.updated_at[..c.updated_at.len().min(10)]),
        ]);
    }
    t
}

pub fn print_cards(cards: &[Card], fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(cards),
        Format::Yaml => emit_yaml(cards),
        Format::Table => {
            println!("{}", render_cards_table(cards));
            Ok(())
        }
    }
}

pub fn print_card(card: &Card, fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(card),
        Format::Yaml => emit_yaml(card),
        Format::Table => {
            println!("ID:       {}", card.id);
            println!("Title:    {}", card.title);
            println!("Status:   {}", card.status);
            println!("Project:  {}", card.project.as_deref().unwrap_or(""));
            println!("Category: {}", card.category.as_deref().unwrap_or(""));
            println!("Tags:     {}", card.tags.join(", "));
            println!("Archived: {}", card.archived);
            println!("Created:  {}", card.created_at);
            println!("Updated:  {}", card.updated_at);
            if !card.description.is_empty() {
                println!("\n--- description ---");
                println!("{}", card.description);
            }
            Ok(())
        }
    }
}

pub fn print_comments(card: &Card, comments: &[Comment], fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(comments),
        Format::Yaml => emit_yaml(comments),
        Format::Table => {
            println!("Comments on #{} ({} total):", card.id, comments.len());
            for (i, c) in comments.iter().enumerate() {
                let edited = c.updated_at != c.created_at;
                println!(
                    "\n[{}] {} {}",
                    i + 1,
                    c.created_at,
                    if edited { "(edited)" } else { "" }
                );
                println!("{}", c.body);
            }
            Ok(())
        }
    }
}

pub fn print_comments_simple(comments: &[Comment], fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(comments),
        Format::Yaml => emit_yaml(comments),
        Format::Table => {
            for (i, c) in comments.iter().enumerate() {
                let edited = c.updated_at != c.created_at;
                println!(
                    "[{}] {} {}\n{}\n",
                    i + 1,
                    c.created_at,
                    if edited { "(edited)" } else { "" },
                    c.body
                );
            }
            Ok(())
        }
    }
}

pub fn print_strings(items: &[String], fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(items),
        Format::Yaml => emit_yaml(items),
        Format::Table => {
            for s in items {
                println!("{s}");
            }
            Ok(())
        }
    }
}

pub fn print_config(cfg: &Config, fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(cfg),
        Format::Yaml => emit_yaml(cfg),
        Format::Table => {
            println!(
                "enable_destructive_delete: {}",
                cfg.enable_destructive_delete
            );
            Ok(())
        }
    }
}

pub fn print_comment(c: &Comment, fmt: Format) -> Result<()> {
    match fmt {
        Format::Json => emit_json(c),
        Format::Yaml => emit_yaml(c),
        Format::Table => {
            println!("ID:      {}", c.id);
            println!("Card:    {}", c.card_id);
            println!("Created: {}", c.created_at);
            println!("Updated: {}", c.updated_at);
            println!("\n{}", c.body);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_format_tty_is_table() {
        assert_eq!(resolve_format(None, None, true), Format::Table);
    }

    #[test]
    fn auto_format_pipe_is_json() {
        assert_eq!(resolve_format(None, None, false), Format::Json);
    }

    #[test]
    fn explicit_flag_overrides_pipe_auto() {
        assert_eq!(
            resolve_format(Some(Format::Table), None, false),
            Format::Table
        );
        assert_eq!(resolve_format(Some(Format::Json), None, true), Format::Json);
    }

    #[test]
    fn env_overrides_auto_but_not_explicit() {
        assert_eq!(resolve_format(None, Some("yaml"), true), Format::Yaml);
        assert_eq!(resolve_format(None, Some("YAML"), false), Format::Yaml);
        assert_eq!(
            resolve_format(Some(Format::Json), Some("yaml"), true),
            Format::Json,
            "explicit flag wins over env"
        );
    }

    #[test]
    fn unknown_env_value_falls_back_to_auto() {
        assert_eq!(resolve_format(None, Some("garbage"), true), Format::Table);
        assert_eq!(resolve_format(None, Some("garbage"), false), Format::Json);
    }

    #[test]
    fn no_color_env_forces_off() {
        assert!(!resolve_color(ColorWhen::Always, true, true));
        assert!(!resolve_color(ColorWhen::Auto, true, true));
    }

    #[test]
    fn color_when_overrides() {
        assert!(resolve_color(ColorWhen::Always, false, false));
        assert!(!resolve_color(ColorWhen::Never, false, true));
        assert!(resolve_color(ColorWhen::Auto, false, true));
        assert!(!resolve_color(ColorWhen::Auto, false, false));
    }
}
