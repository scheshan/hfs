mod server;
mod handler;

use std::path::PathBuf;
use clap::Parser;

pub type Result<T> = anyhow::Result<T>;

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about)]
pub struct Cli {
    #[arg(short, long, default_value = "0.0.0.0:3000", hide_default_value = true, help = "Specify the http listening address, default is 0.0.0.0:3000")]
    addr: Option<String>,

    #[arg(short, long, help = "Specify the dir, default is current directory")]
    dir: Option<PathBuf>,
}

pub async fn run() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    server::run(cli).await
}