use std::path::PathBuf;
use clap::Parser;

pub type Result<T> = anyhow::Result<T>;

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about)]
pub struct Cli {
    #[arg(short, long, default_value = "3000", hide_default_value = true, help = "Specify the http port, default is 3000")]
    port: Option<u16>,

    #[arg(short('H'), long, default_value = "0.0.0.0", hide_default_value = true, help = "Specify the http listening address, default is 0.0.0.0")]
    host: Option<String>,

    #[arg(short, long, help = "Specify the dir, default is current directory")]
    dir: Option<PathBuf>,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    println!("{:?}", cli);

    Ok(())
}