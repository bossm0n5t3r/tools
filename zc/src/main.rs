mod backends;
mod cli;
mod commands;

use std::env;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Commit {
            backend,
            model,
            dry_run,
        }) => commands::commit::run(backend, model.as_deref(), dry_run),
        None => {
            let user = env::var("USER").unwrap_or_else(|_| "world".to_string());

            println!("Hello, {user}!");

            Ok(())
        }
    }
}
