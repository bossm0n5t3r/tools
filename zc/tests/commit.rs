#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_commit(args: &[&str], input: &[u8]) -> Output {
    run_zc("commit", args, input, None)
}

fn run_zc(command: &str, args: &[&str], input: &[u8], expected_args: Option<&str>) -> Output {
    run_zc_with_pi_failure(command, args, input, expected_args, false)
}

fn run_zc_with_pi_failure(
    command: &str,
    args: &[&str],
    input: &[u8],
    expected_args: Option<&str>,
    fail_pi: bool,
) -> Output {
    let mut process = Command::new("sh");
    process
        .arg("-c")
        .arg(
            r#"
            set -eu
            dir=$(mktemp -d)
            trap 'rm -rf "$dir"' EXIT
            cd "$dir"
            cat > git <<'SH'
#!/bin/sh
touch git-called
case "$1" in
    diff)
        if [ "$2" = "--cached" ]; then
            echo staged
        else
            printf '+caf\351\n'
        fi
        ;;
    status) printf ' M tracked.rs\n?? untracked.rs\n' ;;
    commit) echo "committed: $3" ;;
    *) exit 1 ;;
esac
SH
            cat > codex <<'SH'
#!/bin/sh
case "$*" in
    *' review -') [ ! -e git-called ] || exit 1 ;;
esac
[ -z "${EXPECTED_ARGS+x}" ] || [ "$*" = "$EXPECTED_ARGS" ] || exit 1
cat >/dev/null
if [ -f generated ]; then
    echo 'feat: second'
else
    touch generated
    echo 'feat: first'
fi
SH
            cat > pi <<'SH'
#!/bin/sh
[ -z "${EXPECTED_ARGS+x}" ] || [ "$*" = "$EXPECTED_ARGS" ] || exit 1
case "$*" in
    *--tools*)
        cat
        exit 0
        ;;
esac
cat >/dev/null
if [ "${FAIL_PI:-0}" = 1 ]; then
    echo 'simulated pi failure' >&2
    exit 42
fi
echo 'feat: pi'
SH
            chmod +x git codex pi
            PATH="$PWD:/usr/bin:/bin" "$@"
            "#,
        )
        .arg("test")
        .arg(env!("CARGO_BIN_EXE_zc"))
        .arg(command)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(expected_args) = expected_args {
        process.env("EXPECTED_ARGS", expected_args);
    } else {
        process.env_remove("EXPECTED_ARGS");
    }
    process.env("FAIL_PI", if fail_pi { "1" } else { "0" });
    let mut child = process.spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn dry_run_prints_only_the_message() {
    let output = run_commit(&["--dry-run"], b"");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"feat: first\n");
}

#[test]
fn pi_backend_generates_a_commit_message_without_tools() {
    let output = run_zc(
        "commit",
        &["--backend", "pi", "--model", "custom-model", "--dry-run"],
        b"",
        Some("--print --no-session --no-extensions --no-mcp --model custom-model --no-tools"),
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"feat: pi\n");
}

#[test]
fn models_are_selected_per_backend_and_command() {
    for (command, args, expected) in [
        (
            "commit",
            vec!["--dry-run"],
            "--ask-for-approval never exec --sandbox read-only --ephemeral --color never --model gpt-6.3-astra -",
        ),
        (
            "review",
            vec![],
            "--ask-for-approval never exec --sandbox read-only --ephemeral --color never --model gpt-6.2-sol review -",
        ),
        (
            "commit",
            vec!["--model", "custom-model", "--dry-run"],
            "--ask-for-approval never exec --sandbox read-only --ephemeral --color never --model custom-model -",
        ),
        (
            "review",
            vec!["--model", "custom-model"],
            "--ask-for-approval never exec --sandbox read-only --ephemeral --color never --model custom-model review -",
        ),
        (
            "commit",
            vec!["--backend", "pi", "--dry-run"],
            "--print --no-session --no-extensions --no-mcp --no-tools",
        ),
        (
            "review",
            vec!["--backend", "pi"],
            "--print --no-session --no-extensions --no-mcp --tools read,grep,find,ls",
        ),
        (
            "commit",
            vec!["--backend", "pi", "--model", "custom-model", "--dry-run"],
            "--print --no-session --no-extensions --no-mcp --model custom-model --no-tools",
        ),
        (
            "review",
            vec!["--backend", "pi", "--model", "custom-model"],
            "--print --no-session --no-extensions --no-mcp --model custom-model --tools read,grep,find,ls",
        ),
    ] {
        let output = run_zc(command, &args, b"", Some(expected));
        assert!(output.status.success(), "{command} {args:?}: {output:?}");
    }
}

#[test]
fn pi_review_receives_git_context_with_non_utf8_diff() {
    let output = run_zc("review", &["--backend", "pi"], b"", None);
    assert!(output.status.success(), "{output:?}");
    let prompt = String::from_utf8(output.stdout).unwrap();
    assert!(prompt.contains("Git status:\n M tracked.rs\n?? untracked.rs"));
    assert!(prompt.contains("Staged diff:\nstaged"));
    assert!(prompt.contains("Unstaged diff:\n+caf\u{fffd}"));
}

#[test]
fn pi_failure_reports_status_and_stderr() {
    let output = run_zc_with_pi_failure(
        "commit",
        &["--backend", "pi", "--dry-run"],
        b"",
        Some("--print --no-session --no-extensions --no-mcp --no-tools"),
        true,
    );

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Pi failed (exit status: 42)"), "{stderr}");
    assert!(stderr.contains("simulated pi failure"), "{stderr}");
}

#[test]
fn retry_commits_only_the_new_message() {
    let output = run_commit(&[], b"r\ny\n");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.matches("committed:").count(), 1);
    assert!(stdout.ends_with("committed: feat: second\n"));
}

#[test]
fn blank_input_cancels_after_retry() {
    let output = run_commit(&[], b"retry\n\n");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("feat: second"));
    assert!(!stdout.contains("committed:"));
}

#[test]
fn invalid_input_preserves_the_read_error() {
    let output = run_commit(&[], b"\xff\n");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
}
