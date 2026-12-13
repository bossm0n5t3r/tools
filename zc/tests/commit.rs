#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_commit(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(
            r#"
            set -eu
            dir=$(mktemp -d)
            trap 'rm -rf "$dir"' EXIT
            cd "$dir"
            cat > git <<'SH'
#!/bin/sh
case "$1" in
    diff) echo staged ;;
    commit) echo "committed: $3" ;;
    *) exit 1 ;;
esac
SH
            cat > codex <<'SH'
#!/bin/sh
cat >/dev/null
if [ -f generated ]; then
    echo 'feat: second'
else
    touch generated
    echo 'feat: first'
fi
SH
            chmod +x git codex
            PATH="$PWD:/usr/bin:/bin" "$@"
            "#,
        )
        .arg("test")
        .arg(env!("CARGO_BIN_EXE_zc"))
        .arg("commit")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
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
