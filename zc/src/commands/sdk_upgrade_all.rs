use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use crate::commands::confirm_choice::ConfirmChoice;
use crate::commands::util::confirm;
use crate::commands::version::Version;
use anyhow::{Context, Result, ensure};

pub fn run(dry_run: bool, keep_count: usize) -> Result<()> {
    let sdkman_dir = sdkman_dir()?;

    if !dry_run {
        for subcommand in ["selfupdate", "upgrade"] {
            let status = run_sdk(&sdkman_dir, &[subcommand])?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }

    sdk_cleanup(&sdkman_dir, dry_run, keep_count)
}

fn run_sdk(sdkman_dir: &Path, args: &[&str]) -> Result<ExitStatus> {
    let command = format!("sdk {}", args.join(" "));
    println!("\n$ {command}");

    Command::new("bash")
        .env("SDKMAN_DIR", sdkman_dir)
        .args([
            "-c",
            r#"source "$SDKMAN_DIR/bin/sdkman-init.sh" && sdk "$@""#,
            "zc-sdk",
        ])
        .args(args)
        .status()
        .with_context(|| format!("Failed to run {command}"))
}

fn sdk_cleanup(sdkman_dir: &Path, dry_run: bool, keep_count: usize) -> Result<()> {
    println!("\nSDK cleanup");

    let candidates_dir = sdkman_dir.join("candidates");
    let candidates = get_candidates(&candidates_dir, keep_count)?;
    for candidate in candidates {
        let kept_versions = version_names(&candidate.keep);
        let removable_versions = version_names(&candidate.remove);
        println!("\n[{}]", candidate.name);
        println!("  current: {}", candidate.current.raw);
        println!("  keep:    {kept_versions}");
        println!("  remove:  {removable_versions}");

        if candidate.remove.is_empty() {
            println!("  nothing to remove");
            continue;
        }

        if dry_run {
            println!("  [dry-run] no changes made");
            continue;
        }

        let message = format!(
            "Remove these {} version(s) of {}?",
            candidate.remove.len(),
            candidate.name,
        );

        match confirm(&message, 2)? {
            ConfirmChoice::Yes => {
                let current_link = candidates_dir.join(&candidate.name).join("current");
                for version in &candidate.remove {
                    match fs::read_link(&current_link) {
                        Ok(target) if target == candidate.current_target => {}
                        Ok(target) => {
                            eprintln!(
                                "  skipped remaining removals for {}: current link changed from {} to {}",
                                candidate.name,
                                candidate.current_target.display(),
                                target.display(),
                            );
                            break;
                        }
                        Err(error) => {
                            eprintln!(
                                "  skipped remaining removals for {}: cannot read current link: {error}",
                                candidate.name,
                            );
                            break;
                        }
                    }

                    if let Err(error) = remove_candidate(sdkman_dir, &candidate.name, version) {
                        eprintln!(
                            "  failed to uninstall {} {}: {error:#}",
                            candidate.name, version.raw,
                        );
                    }
                }
            }
            _ => {
                println!("Skipped {}.", candidate.name);
            }
        }
    }

    Ok(())
}

fn sdkman_dir() -> Result<PathBuf> {
    let sdkman_dir = match env::var_os("SDKMAN_DIR").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => {
            let home = env::var_os("HOME")
                .filter(|dir| !dir.is_empty())
                .context("HOME is not set or is empty")?;
            PathBuf::from(home).join(".sdkman")
        }
    };

    Ok(sdkman_dir)
}

fn get_candidates(candidates_dir: &Path, keep_count: usize) -> Result<Vec<Candidate>> {
    ensure!(keep_count > 0, "keep_count must be at least 1");

    let entries = fs::read_dir(candidates_dir)
        .with_context(|| format!("Cannot read {}", candidates_dir.display()))?;
    let mut candidates = Vec::new();

    'candidate: for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| anyhow::anyhow!("Invalid candidate name: {name:?}"))?;
        if name == "java" {
            println!("\n[java]\n  skipped: Java requires cleanup by major version");
            continue;
        }

        let path = entry.path();
        let mut versions = Vec::new();

        for version in fs::read_dir(&path)? {
            let version = version?;
            if version.file_name() == "current" || !version.file_type()?.is_dir() {
                continue;
            }

            let version_name = version
                .file_name()
                .into_string()
                .map_err(|name| anyhow::anyhow!("Invalid version name: {name:?}"))?;
            let Some(version) = Version::parse(&version_name) else {
                eprintln!("[{name}]\n  skipped: unsupported version '{version_name}'");
                continue 'candidate;
            };
            versions.push(version);
        }

        if versions.is_empty() {
            continue;
        }

        let target = match fs::read_link(path.join("current")) {
            Ok(target) => target,
            Err(error) => {
                eprintln!("[{name}]\n  skipped: cannot read current link: {error}");
                continue;
            }
        };

        let Some(current_raw) = target.file_name().and_then(|name| name.to_str()) else {
            eprintln!("[{name}]\n  skipped: invalid current link target");
            continue;
        };

        let Some(current) = versions
            .iter()
            .find(|version| version.raw == current_raw)
            .cloned()
        else {
            eprintln!("[{name}]\n  skipped: current version '{current_raw}' was not found");
            continue;
        };

        let mut keep = Vec::new();
        let mut remove = Vec::new();
        versions.sort_unstable_by(|left, right| right.compare(left));

        for (index, version) in versions.into_iter().enumerate() {
            if index < keep_count || version.raw == current.raw {
                keep.push(version);
            } else {
                remove.push(version);
            }
        }

        candidates.push(Candidate {
            name,
            current,
            current_target: target,
            keep,
            remove,
        });
    }

    Ok(candidates)
}

struct Candidate {
    name: String,
    current: Version,
    current_target: PathBuf,
    keep: Vec<Version>,
    remove: Vec<Version>,
}

fn version_names(versions: &[Version]) -> String {
    if versions.is_empty() {
        return "none".to_owned();
    }

    versions
        .iter()
        .map(|version| version.raw.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn remove_candidate(sdkman_dir: &Path, candidate_name: &str, version: &Version) -> Result<()> {
    let status = run_sdk(sdkman_dir, &["uninstall", candidate_name, &version.raw])?;
    ensure!(status.success(), "{status}");
    Ok(())
}
