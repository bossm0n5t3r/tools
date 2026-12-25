use std::path::Path;
use std::process::{Command, ExitStatus};

use anyhow::{Context, Result, bail};

pub fn run(gradle_version: &str) -> Result<()> {
    if !is_executable(Path::new("./gradlew")) {
        bail!("gradle-wrapper: ./gradlew not found or not executable");
    }

    let gradle_version = if gradle_version.is_empty() {
        "latest"
    } else {
        gradle_version
    };

    run_gradlew(&[":wrapper", "--gradle-version", gradle_version])?;
    run_gradlew(&[":wrapper"])
}

fn run_gradlew(args: &[&str]) -> Result<()> {
    let status = Command::new("./gradlew")
        .args(args)
        .status()
        .context("Failed to execute ./gradlew")?;

    if !status.success() {
        std::process::exit(exit_code(status));
    }

    Ok(())
}

fn exit_code(status: ExitStatus) -> i32 {
    #[cfg(unix)]
    if let Some(signal) = {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    } {
        return 128 + signal;
    }

    status.code().unwrap_or(1)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}
