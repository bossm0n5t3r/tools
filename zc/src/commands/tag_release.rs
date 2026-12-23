use std::path::Path;
use std::process::{Command, Output};

use anyhow::{Context, Result, bail, ensure};

use crate::version_source::{VersionSource, validate_version};

pub fn run(
    source: VersionSource,
    version: Option<&str>,
    time: Option<&str>,
    no_push: bool,
    remote: &str,
) -> Result<()> {
    let repo_root = git_stdout(&["rev-parse", "--show-toplevel"])?;
    let version = match version {
        Some(version) => version.to_owned(),
        None => source.read(Path::new(&repo_root))?,
    };
    validate_version(&version)?;
    let tag = format!("v{version}");
    let tag_ref = format!("refs/tags/{tag}");

    ensure!(
        git_stdout(&["status", "--porcelain", "--untracked-files=all"])?.is_empty(),
        "Working tree has uncommitted changes"
    );

    let branch = git_output(&["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    ensure!(branch.status.success(), "HEAD is detached");
    let branch = String::from_utf8(branch.stdout)?;
    let branch = branch.trim();
    ensure!(branch == "master", "Not on master: {branch}");

    let tag_lookup = git_output(&["rev-parse", "--quiet", "--verify", &tag_ref])?;
    ensure!(
        !tag_lookup.status.success(),
        "Tag already exists locally: {tag}"
    );

    let head = git_stdout(&["rev-parse", "HEAD"])?;
    if !no_push {
        check_remote(remote, &head, &tag_ref, &tag)?;
    }

    let mut tag_command = Command::new("git");
    tag_command.args(["tag", "-a", &tag, "-m", &tag, &head]);
    if let Some(time) = time {
        tag_command.env("GIT_COMMITTER_DATE", format!("{} {time}", local_date()?));
    }
    let status = tag_command.status().context("Failed to execute git tag")?;
    ensure!(status.success(), "Failed to create tag {tag}");

    let tagger_date = git_stdout(&["for-each-ref", "--format=%(taggerdate:iso)", &tag_ref])?;
    println!("Created {tag} at {tagger_date}");

    if no_push {
        println!("Push with: git push --no-follow-tags -- {remote} {tag_ref}");
        return Ok(());
    }

    let push = Command::new("git")
        .args(["push", "--no-follow-tags", "--", remote, &tag_ref])
        .status()
        .context("Failed to execute git push")
        .and_then(|status| {
            ensure!(status.success(), "Push failed");
            Ok(())
        });
    if let Err(push_error) = push {
        match git_stdout(&["tag", "-d", &tag]) {
            Ok(_) => bail!("{push_error:#}; removed local tag {tag}"),
            Err(cleanup_error) => {
                bail!("{push_error:#}; could not remove local tag {tag}: {cleanup_error:#}");
            }
        }
    }

    println!("Pushed {tag} to {remote}");
    Ok(())
}

fn check_remote(remote: &str, head: &str, tag_ref: &str, tag: &str) -> Result<()> {
    const MASTER_REF: &str = "refs/heads/master";
    let target = git_stdout(&["remote", "get-url", "--push", "--all", "--", remote])?;
    ensure!(
        target.lines().count() == 1,
        "Expected one push URL for {remote}"
    );
    let resolved = git_stdout(&["ls-remote", "--get-url", "--", &target])?;
    ensure!(
        resolved == target,
        "Push URL for {remote} resolves to a different URL when queried"
    );
    let output = git_output(&["ls-remote", "--refs", "--", &target, MASTER_REF, tag_ref])?;
    let refs = checked_stdout(output, "git ls-remote")?;
    let mut master = None;
    for (object, reference) in refs.lines().filter_map(|line| line.split_once('\t')) {
        ensure!(
            reference != tag_ref,
            "Tag already exists on the push target: {tag}"
        );
        if reference == MASTER_REF {
            master = Some(object);
        }
    }
    let master = master.context("Push target has no refs/heads/master branch")?;
    ensure!(
        head == master,
        "HEAD does not match the push target's master branch; push or pull master first"
    );
    Ok(())
}

fn local_date() -> Result<String> {
    let output = Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .context("Failed to execute date")?;
    ensure!(
        output.status.success(),
        "date failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn git_output(args: &[&str]) -> Result<Output> {
    Command::new("git")
        .args(args)
        .output()
        .with_context(|| format!("Failed to execute git {}", args.join(" ")))
}

fn git_stdout(args: &[&str]) -> Result<String> {
    checked_stdout(git_output(args)?, &format!("git {}", args.join(" ")))
}

fn checked_stdout(output: Output, command: &str) -> Result<String> {
    ensure!(
        output.status.success(),
        "{command} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
