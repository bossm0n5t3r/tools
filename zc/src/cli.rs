use std::num::NonZeroUsize;

use clap::{Parser, Subcommand};

use crate::backends::Backend;
use crate::language::Language;
use crate::time::parse_time;
use crate::toggle::Toggle;
use crate::version_source::VersionSource;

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

    /// Update or regenerate the Gradle wrapper
    GradleWrapper {
        /// Gradle version to use
        #[arg(value_name = "GRADLE_VERSION", default_value = "latest")]
        gradle_version: String,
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

    /// Create an annotated release tag and push it
    TagRelease {
        /// Release version; skips reading from the version source
        #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
        version: Option<String>,

        /// Version source to read the release version from
        #[arg(long, value_enum, default_value_t)]
        version_source: VersionSource,

        /// Time to use for the tag (HH:mm:ss, local time zone)
        #[arg(value_name = "HH:mm:ss", value_parser = parse_time)]
        time: Option<String>,

        /// Create the tag without pushing it
        #[arg(long)]
        no_push: bool,

        /// Name of the Git remote to push the tag to
        #[arg(
            long,
            default_value = "origin",
            value_parser = clap::builder::NonEmptyStringValueParser::new(),
        )]
        remote: String,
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

    #[test]
    fn tag_release_defaults_to_gradle_and_validates_time() {
        let cli = Cli::try_parse_from(["zc", "tag-release"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::TagRelease {
                version: None,
                version_source: VersionSource::Gradle,
                time: None,
                no_push: false,
                remote,
            }) if remote == "origin"
        ));

        let cli = Cli::try_parse_from(["zc", "tag-release", "23:59:59", "--no-push"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::TagRelease {
                time: Some(time),
                no_push: true,
                ..
            }) if time == "23:59:59"
        ));

        let cli = Cli::try_parse_from([
            "zc",
            "tag-release",
            "--version",
            "1.2.3",
            "--version-source",
            "gradle-properties",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::TagRelease {
                version: Some(version),
                version_source: VersionSource::GradleProperties,
                ..
            }) if version == "1.2.3"
        ));

        assert!(Cli::try_parse_from(["zc", "tag-release", "--version", ""]).is_err());

        for invalid in ["24:00:00", "9:08:07"] {
            assert!(
                Cli::try_parse_from(["zc", "tag-release", invalid]).is_err(),
                "accepted {invalid}"
            );
        }
    }
}
