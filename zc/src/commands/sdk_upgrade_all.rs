use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use crate::commands::confirm_choice::ConfirmChoice;
use crate::commands::java_version::JavaVersion;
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
        println!("\n[{}]", candidate.name);
        println!("  current: {}", candidate.current.raw);

        for (key, group) in candidate.groups.iter().rev() {
            let indent = if let VersionGroupKey::Java { major, provider } = key {
                println!("  Java {major} ({provider})");
                "    "
            } else {
                "  "
            };
            println!("{indent}keep:    {}", version_names(&group.keep));
            println!("{indent}remove:  {}", version_names(&group.remove));
        }

        let removals: Vec<_> = candidate
            .groups
            .values()
            .rev()
            .flat_map(|group| &group.remove)
            .collect();
        if removals.is_empty() {
            println!("  nothing to remove");
            continue;
        }

        if dry_run {
            println!("  [dry-run] no changes made");
            continue;
        }

        let message = format!(
            "Remove {} versions [{}]?",
            candidate.name,
            version_names(removals.iter().copied()),
        );

        match confirm(&message, 2)? {
            ConfirmChoice::Yes => {
                let current_link = candidates_dir.join(&candidate.name).join("current");
                for version in removals {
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

    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| anyhow::anyhow!("Invalid candidate name: {name:?}"))?;

        let path = entry.path();
        let mut raw_versions = Vec::new();

        for version in fs::read_dir(&path)? {
            let version = version?;
            if version.file_name() == "current" || !version.file_type()?.is_dir() {
                continue;
            }

            let version_name = version
                .file_name()
                .into_string()
                .map_err(|name| anyhow::anyhow!("Invalid version name: {name:?}"))?;
            raw_versions.push(version_name);
        }

        if raw_versions.is_empty() {
            continue;
        }

        let versions = match sorted_version_groups(&name, &raw_versions) {
            Ok(versions) => versions,
            Err(version_name) => {
                eprintln!("[{name}]\n  skipped: unsupported version '{version_name}'");
                continue;
            }
        };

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
            .values()
            .flatten()
            .find(|version| version.raw == current_raw)
            .cloned()
        else {
            eprintln!("[{name}]\n  skipped: current version '{current_raw}' was not found");
            continue;
        };

        let mut groups = BTreeMap::<_, VersionGroup>::new();
        for (key, versions) in versions {
            let group = groups.entry(key).or_default();
            for (index, version) in versions.into_iter().enumerate() {
                if index < keep_count || version.raw == current.raw {
                    group.keep.push(version);
                } else {
                    group.remove.push(version);
                }
            }
        }

        candidates.push(Candidate {
            name,
            current,
            current_target: target,
            groups,
        });
    }

    Ok(candidates)
}

fn sorted_version_groups<'a>(
    candidate_name: &str,
    raw_versions: &'a [String],
) -> Result<BTreeMap<VersionGroupKey, Vec<Version>>, &'a str> {
    if candidate_name != "java" {
        let mut versions: Vec<_> = raw_versions
            .iter()
            .map(|raw| Version::parse(raw).ok_or(raw.as_str()))
            .collect::<Result<_, _>>()?;
        versions.sort_unstable_by(|left, right| right.compare(left));
        return Ok(BTreeMap::from([(VersionGroupKey::Sdk, versions)]));
    }

    let mut java_groups = BTreeMap::<_, Vec<JavaVersion<'_>>>::new();
    for raw in raw_versions {
        let Some(java) = JavaVersion::parse(raw) else {
            eprintln!("[java]\n  kept unsupported version '{raw}'");
            continue;
        };
        java_groups
            .entry((java.version.major(), java.provider))
            .or_default()
            .push(java);
    }

    Ok(java_groups
        .into_iter()
        .map(|((major, provider), mut versions)| {
            versions.sort_unstable_by(|left, right| right.compare(left));
            (
                VersionGroupKey::Java {
                    major,
                    provider: provider.to_owned(),
                },
                versions.into_iter().map(|java| java.version).collect(),
            )
        })
        .collect())
}

struct Candidate {
    name: String,
    current: Version,
    current_target: PathBuf,
    groups: BTreeMap<VersionGroupKey, VersionGroup>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum VersionGroupKey {
    Sdk,
    Java { major: u64, provider: String },
}

#[derive(Default)]
struct VersionGroup {
    keep: Vec<Version>,
    remove: Vec<Version>,
}

fn version_names<'a>(versions: impl IntoIterator<Item = &'a Version>) -> String {
    let names: Vec<_> = versions
        .into_iter()
        .map(|version| version.raw.as_str())
        .collect();
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

fn remove_candidate(sdkman_dir: &Path, candidate_name: &str, version: &Version) -> Result<()> {
    let status = run_sdk(sdkman_dir, &["uninstall", candidate_name, &version.raw])?;
    ensure!(status.success(), "{status}");
    Ok(())
}
