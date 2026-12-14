#![cfg(unix)]

use std::process::{Command, Output};

fn run_brew_upgrade_all(fail_at: &str) -> Output {
    Command::new("sh")
        .arg("-c")
        .arg(
            r#"
            set -eu
            dir=$(mktemp -d)
            trap 'rm -rf "$dir"' EXIT
            cat > "$dir/brew" <<'SH'
#!/bin/sh
echo "$# $*"
if [ "$1" = "$FAIL_AT" ]; then
    if [ "$1" = doctor ]; then
        echo "Warning: deprecated formula" >&2
        exit 1
    fi
    exit 2
fi
SH
            chmod +x "$dir/brew"
            PATH="$dir" "$1" brew-upgrade-all
            "#,
        )
        .arg("test")
        .arg(env!("CARGO_BIN_EXE_zc"))
        .env("FAIL_AT", fail_at)
        .output()
        .unwrap()
}

#[test]
fn runs_all_steps_in_order_with_separate_arguments() {
    let output = run_brew_upgrade_all("");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"1 update-reset\n1 update\n2 upgrade --greedy\n1 autoremove\n1 cleanup\n1 doctor\n"
    );
}

#[test]
fn stops_and_preserves_the_exit_code() {
    let output = run_brew_upgrade_all("upgrade");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        output.stdout,
        b"1 update-reset\n1 update\n2 upgrade --greedy\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn forwards_doctor_warning_without_an_extra_error() {
    let output = run_brew_upgrade_all("doctor");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, b"Warning: deprecated formula\n");
}
