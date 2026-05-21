use crate::{handler, Cli};
use crate::Result;
use std::env;
use std::path::PathBuf;
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::signal;
use tracing::{info, warn};

pub struct ServerState {
    base_dir: PathBuf,
}

impl ServerState {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }
}

pub async fn run(cli: Cli) -> Result<()> {
    let addr = cli.addr.unwrap();
    let base_dir = resolve_base_dir(cli.dir)?;

    info!("Base directory is {}", base_dir.display());

    let listener = TcpListener::bind(&addr).await?;

    info!("Server listening on {}", addr);

    let router = Router::default()
        .route("/favicon.ico", get(handler::favicon))
        .route("/", get(|| async { "Hello, world!" }));
    axum::serve(listener, router).with_graceful_shutdown(shutdown_signal()).await?;

    info!("Exited");

    Ok(())
}

fn resolve_base_dir(input: Option<PathBuf>) -> Result<PathBuf> {
    let current_dir = env::current_dir()?;
    let input = input.unwrap_or(current_dir.clone());

    if input.is_absolute() {
        return Ok(input);
    }

    Ok(current_dir.join(input).canonicalize()?)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Received shutdown signal");
}