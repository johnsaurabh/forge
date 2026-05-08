//! CLI definition and subcommand dispatch using `clap`.

use anyhow::Result;
use clap::{Parser, Subcommand};

/// forge — a dependency-aware, incremental, parallel build system.
#[derive(Debug, Parser)]
#[command(name = "forge", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Build all targets, or a specific target and its dependencies.
    Build {
        /// Target to build. Builds all targets when omitted.
        target: Option<String>,
    },
    /// Remove the .forge-cache directory.
    Clean,
    /// Print the dependency graph as ASCII art.
    Graph,
    /// Show which targets are stale (would rebuild) vs cached.
    Status,
}

impl Cli {
    /// Dispatch the parsed command to the appropriate handler.
    pub async fn run(self) -> Result<()> {
        match self.command {
            Command::Build { target } => crate::executor::run_build(target).await,
            Command::Clean               => crate::cache::clean(),
            Command::Graph               => crate::graph::print_graph(),
            Command::Status              => crate::executor::run_status(),
        }
    }
}
