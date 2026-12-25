#![cfg(unix)]

use std::process::{Command, Output};

fn run(args: &[&str], setup: &str) -> Output {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            r#"
            set -eu
            dir=$(mktemp -d)
            trap 'rm -rf "$dir"' EXIT
            cd "$dir"
            {setup}
            binary=$1
            shift
            PATH="$dir:/usr/bin:/bin" "$binary" "$@"
            "#,
        ))
        .arg("test")
        .arg(env!("CARGO_BIN_EXE_zc"))
        .args(args)
        .output()
        .unwrap()
}

const CREATE_GRADLEW: &str = r#"
cat > gradlew <<'SH'
#!/bin/sh
printf '%s\n' "$*"
if [ "${KILL_ON:-}" = "$*" ]; then
    kill -TERM $$
fi
if [ "${FAIL_ON:-}" = "$*" ]; then
    exit 2
fi
SH
chmod +x gradlew
"#;

#[test]
fn updates_wrapper_with_latest_version_by_default() {
    let output = run(&["gradle-wrapper"], CREATE_GRADLEW);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        ":wrapper --gradle-version latest\n:wrapper\n"
    );
}

#[test]
fn forwards_the_requested_gradle_version() {
    let output = run(&["gradle-wrapper", "8.14"], CREATE_GRADLEW);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        ":wrapper --gradle-version 8.14\n:wrapper\n"
    );
}

#[test]
fn treats_an_empty_gradle_version_as_latest() {
    let output = run(&["gradle-wrapper", ""], CREATE_GRADLEW);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        ":wrapper --gradle-version latest\n:wrapper\n"
    );
}

#[test]
fn reports_missing_or_non_executable_gradlew() {
    for setup in ["", "touch gradlew"] {
        let output = run(&["gradle-wrapper"], setup);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("gradle-wrapper: ./gradlew not found or not executable")
        );
    }
}

#[test]
fn stops_when_the_first_wrapper_command_fails() {
    let output = run(
        &["gradle-wrapper", "8.14"],
        &format!("{CREATE_GRADLEW}\nexport FAIL_ON=':wrapper --gradle-version 8.14'"),
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        ":wrapper --gradle-version 8.14\n"
    );
}

#[test]
fn preserves_the_exit_code_for_signal_termination() {
    let output = run(
        &["gradle-wrapper", "8.14"],
        &format!("{CREATE_GRADLEW}\nexport KILL_ON=':wrapper --gradle-version 8.14'"),
    );
    assert_eq!(output.status.code(), Some(143), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        ":wrapper --gradle-version 8.14\n"
    );
}
