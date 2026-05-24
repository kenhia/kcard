use anyhow::Result;
use clap::Subcommand;
use serde_json::json;

use crate::client::Client;
use crate::output::{self, Format};

#[derive(Debug, Subcommand)]
pub enum ConfigCmd {
    /// Print the current configuration.
    Get,
    /// Set a configuration key.
    #[command(subcommand)]
    Set(ConfigSet),
}

#[derive(Debug, Subcommand)]
pub enum ConfigSet {
    /// Toggle the destructive-delete gate (FR-034 / FR-035).
    EnableDestructiveDelete { value: bool },
}

pub fn run(client: &Client, fmt: Format, cmd: ConfigCmd) -> Result<()> {
    match cmd {
        ConfigCmd::Get => {
            let cfg = crate::client::wrap(client.get_config())?;
            output::print_config(&cfg, fmt)
        }
        ConfigCmd::Set(ConfigSet::EnableDestructiveDelete { value }) => {
            let cfg = crate::client::wrap(
                client.patch_config(json!({ "enable_destructive_delete": value })),
            )?;
            output::print_config(&cfg, fmt)
        }
    }
}
