use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum VersionSource {
    #[default]
    Gradle,
    GradleProperties,
}

impl VersionSource {
    pub fn read(self, repo_root: &Path) -> Result<String> {
        match self {
            Self::Gradle => read_gradle(repo_root),
            Self::GradleProperties => read_gradle_properties(repo_root),
        }
    }
}

pub fn validate_version(version: &str) -> Result<()> {
    ensure!(
        !version.is_empty()
            && !version
                .chars()
                .any(|character| character.is_whitespace() || character.is_control()),
        "Invalid version: {version:?}"
    );
    ensure!(version != "unspecified", "Project version is unspecified");
    Ok(())
}

fn read_gradle(repo_root: &Path) -> Result<String> {
    let wrapper = repo_root.join("gradlew");
    let executable = if wrapper.is_file() {
        wrapper
    } else {
        PathBuf::from("gradle")
    };
    let output = Command::new(&executable)
        .current_dir(repo_root)
        .args(["-q", "properties"])
        .output()
        .with_context(|| format!("Failed to execute {}", executable.display()))?;
    ensure!(
        output.status.success(),
        "{} -q properties failed: {}",
        executable.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let stdout = String::from_utf8(output.stdout)?;
    let version = stdout
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("version:"))
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .context("Could not read project version from Gradle properties output")?;

    Ok(version.to_owned())
}

fn read_gradle_properties(repo_root: &Path) -> Result<String> {
    let path = repo_root.join("gradle.properties");
    let content =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    let version = content
        .lines()
        .find_map(|line| line.strip_prefix("version="))
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .with_context(|| format!("Could not read version from {}", path.display()))?;

    Ok(version.to_owned())
}
