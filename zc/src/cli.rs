use std::num::NonZeroUsize;

use clap::{Parser, Subcommand};

use crate::backends::Backend;
use crate::language::Language;
use crate::toggle::Toggle;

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

    /// Review changes with an AI backend
    Review {
        /// AI backend
        #[arg(short, long, value_enum, default_value_t)]
        backend: Backend,

        /// Override the backend's default model
        #[arg(short, long)]
        model: Option<String>,

        /// Language for the review
        #[arg(long, value_enum, default_value_t)]
        language: Language,
    },

    /// Enable or disable Touch ID for sudo on macOS
    TouchIdForSudo {
        /// Set whether sudo can use Touch ID
        #[arg(value_enum)]
        toggle: Toggle,
    },

    /// Reset Homebrew repositories and upgrade formulae and casks
    ///
    /// Warning: `brew update-reset` discards local commits and uncommitted
    /// changes in Homebrew and tap repositories.
    BrewUpgradeAll,

    /// Update SDKMAN, upgrade installed SDKs, and clean up old versions
    SdkUpgradeAll {
        /// Number of latest versions to keep per SDK or Java provider and major, plus the current version
        #[arg(value_name = "VERSIONS_TO_KEEP", default_value = "3")]
        keep_count: NonZeroUsize,

        /// Show which installed versions would be removed without making changes
        #[arg(short = 'n', long)]
        dry_run: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn touch_id_for_sudo_requires_explicit_action() {
        assert!(
            Cli::try_parse_from(["zc", "touch-id-for-sudo"]).is_err(),
            "omitting the action must not enable Touch ID implicitly"
        );

        for (action, expected) in [("enable", Toggle::Enable), ("disable", Toggle::Disable)] {
            let cli = Cli::try_parse_from(["zc", "touch-id-for-sudo", action]).unwrap();
            assert!(matches!(
                cli.command,
                Some(Command::TouchIdForSudo { toggle }) if toggle == expected
            ));
        }
    }
}
