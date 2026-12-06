use clap::{Parser, Subcommand};

use crate::backends::Backend;

#[derive(Debug, Parser)]
#[command(version, about = "Personal command-line toolkit")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create an AI-powered Git commit
    Commit {
        /// AI backend
        #[arg(short, long, value_enum, default_value_t)]
        backend: Backend,

        /// Override the backend's default model
        #[arg(short, long)]
        model: Option<String>,

        /// Generate a commit message without committing
        #[arg(long)]
        dry_run: bool,
    },
}
