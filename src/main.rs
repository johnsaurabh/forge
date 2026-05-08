//! forge — entry point. Parses the CLI and dispatches to subcommands.

mod cache;
mod cli;
mod config;
mod display;
mod error;
mod executor;
mod graph;

use anyhow::Result;
use cli::Cli;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    cli.run().await
}
