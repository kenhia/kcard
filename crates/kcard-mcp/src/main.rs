//! `kcard-mcp` — stdio MCP server backed directly by `kcard-core`.
//!
//! Tracing is routed to stderr; stdout is reserved for the MCP wire
//! protocol per the rmcp transport contract.

mod tools;

use anyhow::Result;
use rmcp::transport::io::stdio;
use rmcp::ServiceExt;
use tracing_subscriber::EnvFilter;

use crate::tools::KcardServer;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("KCARD_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let database_url =
        std::env::var("DATABASE_URL").map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?;

    let pool = kcard_core::connect(&database_url).await?;
    let server = KcardServer::new(pool);

    let running = server
        .serve(stdio())
        .await
        .map_err(|e| anyhow::anyhow!("MCP server failed: {e}"))?;

    running
        .waiting()
        .await
        .map_err(|e| anyhow::anyhow!("MCP transport closed with error: {e}"))?;
    Ok(())
}
