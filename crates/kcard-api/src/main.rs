use std::net::SocketAddr;
use std::sync::Arc;

use kcard_api::{build_router, AppState};
use kcard_core::connect;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    let database_url =
        std::env::var("DATABASE_URL").map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?;
    let listen_addr: SocketAddr = std::env::var("KCARD_LISTEN_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()?;

    let pool = connect(&database_url).await?;
    let state = AppState {
        pool: Arc::new(pool),
    };

    let app = build_router(state);

    tracing::info!(%listen_addr, "kcard-api listening");
    let listener = tokio::net::TcpListener::bind(listen_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn init_tracing() {
    let env = std::env::var("KCARD_ENV").unwrap_or_else(|_| "prod".to_string());
    let filter = EnvFilter::try_from_env("KCARD_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    if env == "dev" {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .json()
            .init();
    }
}
