mod cli;
mod commands;

use std::env;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Commit { model, dry_run }) => commands::commit::run(&model, dry_run),
        None => {
            let user = env::var("USER").unwrap_or_else(|_| "world".to_string());

            println!("Hello, {user}!");

            Ok(())
        }
    }
}
