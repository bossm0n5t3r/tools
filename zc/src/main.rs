mod backends;
mod cli;
mod commands;
mod language;
mod time;
mod toggle;
mod version_source;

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
        Some(Command::Review {
            backend,
            model,
            language,
        }) => commands::review::run(backend, model.as_deref(), language),
        Some(Command::TouchIdForSudo { toggle }) => commands::touch_id_for_sudo::run(toggle),
        Some(Command::GradleWrapper { gradle_version }) => {
            commands::gradle_wrapper::run(&gradle_version)
        }
        Some(Command::BrewUpgradeAll) => commands::brew_upgrade_all::run(),
        Some(Command::SdkUpgradeAll {
            keep_count,
            dry_run,
        }) => commands::sdk_upgrade_all::run(dry_run, keep_count.get()),
        Some(Command::TagRelease {
            version,
            version_source,
            time,
            no_push,
            remote,
        }) => commands::tag_release::run(
            version_source,
            version.as_deref(),
            time.as_deref(),
            no_push,
            &remote,
        ),
        None => {
            let user = env::var("USER").unwrap_or_else(|_| "world".to_string());

            println!("Hello, {user}!");

            Ok(())
        }
    }
}
