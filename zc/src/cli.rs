use clap::{Parser, Subcommand};

const DEFAULT_MODEL: &str = "openai/gpt-6.2-sol";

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
        /// OpenCode model (provider/model)
        #[arg(short, long, default_value = DEFAULT_MODEL)]
        model: String,

        /// Generate a commit message without committing
        #[arg(long)]
        dry_run: bool,
    },
}
