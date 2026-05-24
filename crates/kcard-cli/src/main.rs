//! kcard — single-user Kanban CLI (REST client + MCP entry point).

mod client;
mod cmd;
mod output;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use is_terminal::IsTerminal;
use std::process::ExitCode;

use crate::output::{resolve_color, resolve_format, ColorWhen, Format};

#[derive(Debug, Parser)]
#[command(
    name = "kcard",
    version,
    about = "kcard — single-user Kanban (CLI over REST)"
)]
struct Cli {
    /// API base URL.
    #[arg(
        long,
        env = "KCARD_SERVER",
        default_value = "http://localhost:8080",
        global = true
    )]
    server: String,

    /// Output format. Auto-detects table on TTY, JSON when piped.
    #[arg(long, value_enum, env = "KCARD_FORMAT", global = true)]
    format: Option<Format>,

    /// When to use ANSI color in output.
    #[arg(long, value_enum, default_value_t = ColorWhen::Auto, global = true)]
    color: ColorWhen,

    /// Suppress non-error output.
    #[arg(long, short = 'q', global = true)]
    quiet: bool,

    /// Increase verbosity (`-v` info, `-vv` debug).
    #[arg(long, short = 'v', global = true, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    cmd: TopCmd,
}

#[derive(Debug, Subcommand)]
enum TopCmd {
    /// Card operations.
    #[command(subcommand)]
    Cards(cmd::cards::CardsCmd),
    /// Comment operations.
    #[command(subcommand)]
    Comments(cmd::comments::CommentsCmd),
    /// List distinct project values across all cards.
    Projects,
    /// List distinct category values.
    Categories,
    /// List distinct tag values.
    Tags,
    /// Read or modify system configuration.
    #[command(subcommand)]
    Config(cmd::config::ConfigCmd),
    /// Execute the kcard-mcp server on stdio (replaces this process).
    Mcp,
    /// Print version and exit.
    Version,
    /// Emit shell completion script for the requested shell.
    Completions { shell: clap_complete::Shell },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match dispatch(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if let Some(api) = err.downcast_ref::<client::ApiError>() {
                eprintln!("error: {api}");
                return ExitCode::from(api.exit_code() as u8);
            }
            eprintln!("error: {err:#}");
            ExitCode::from(1)
        }
    }
}

fn dispatch(cli: Cli) -> Result<()> {
    let stdout_tty = std::io::stdout().is_terminal();
    let no_color = std::env::var_os("NO_COLOR").is_some();
    let _use_color = resolve_color(cli.color, no_color, stdout_tty);
    let fmt = resolve_format(
        cli.format,
        std::env::var("KCARD_FORMAT").ok().as_deref(),
        stdout_tty,
    );

    let _ = cli.quiet;
    let _ = cli.verbose;

    match cli.cmd {
        TopCmd::Cards(c) => {
            let client = client::Client::new(&cli.server)?;
            cmd::cards::run(&client, fmt, c)
        }
        TopCmd::Comments(c) => {
            let client = client::Client::new(&cli.server)?;
            cmd::comments::run(&client, fmt, c)
        }
        TopCmd::Projects => {
            let client = client::Client::new(&cli.server)?;
            cmd::metadata::projects(&client, fmt)
        }
        TopCmd::Categories => {
            let client = client::Client::new(&cli.server)?;
            cmd::metadata::categories(&client, fmt)
        }
        TopCmd::Tags => {
            let client = client::Client::new(&cli.server)?;
            cmd::metadata::tags(&client, fmt)
        }
        TopCmd::Config(c) => {
            let client = client::Client::new(&cli.server)?;
            cmd::config::run(&client, fmt, c)
        }
        TopCmd::Mcp => exec_mcp(),
        TopCmd::Version => {
            println!("kcard {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        TopCmd::Completions { shell } => {
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "kcard", &mut std::io::stdout());
            Ok(())
        }
    }
}

#[cfg(unix)]
fn exec_mcp() -> Result<()> {
    use std::os::unix::process::CommandExt;
    let err = std::process::Command::new("kcard-mcp").exec();
    Err(anyhow::anyhow!("failed to exec kcard-mcp: {err}"))
}

#[cfg(not(unix))]
fn exec_mcp() -> Result<()> {
    let status = std::process::Command::new("kcard-mcp").status()?;
    std::process::exit(status.code().unwrap_or(1));
}
