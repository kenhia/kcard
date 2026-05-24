pub mod cards;
pub mod comments;
pub mod config;
pub mod metadata;

use anyhow::{Context, Result};
use std::io::{self, Read};

/// Read body text from a literal value, file path (or `-` for stdin),
/// or fall back to stdin if all are None.
pub fn read_body(
    literal: Option<&str>,
    file: Option<&str>,
    stdin_fallback: bool,
) -> Result<String> {
    if let Some(s) = literal {
        return Ok(s.to_string());
    }
    if let Some(path) = file {
        if path == "-" {
            return read_stdin();
        }
        return std::fs::read_to_string(path).with_context(|| format!("reading {path}"));
    }
    if stdin_fallback {
        return read_stdin();
    }
    anyhow::bail!("no body provided (use --body, --body-file, or --description-file)");
}

fn read_stdin() -> Result<String> {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .context("reading stdin")?;
    Ok(buf)
}
