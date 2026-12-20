#![cfg(unix)]

use std::process::{Command, Output};

fn run_sdk_upgrade_all(args: &[&str], answer: &str, fail_at: &str, switch_after: &str) -> Output {
    Command::new("sh")
        .args([
            "-c",
            r#"
            set -eu
            dir=$(mktemp -d "${TMPDIR:-/tmp}/zc sdk.XXXXXX")
            trap 'rm -rf "$dir"' EXIT
            mkdir -p "$dir/bin" "$dir/candidates/gradle"
            for version in 8.9 8.10 8.11 8.12 8.13 8.14; do
                mkdir "$dir/candidates/gradle/$version"
            done
            ln -s 8.9 "$dir/candidates/gradle/current"
            for version in 25.0.5.1+10-tem 25.0.5.1+2-tem 25.0.4-tem 25.0.2-graalce 22.fx-zulu 21.0.12+1.1-tem 17.0.20-tem 8.0.504-amzn; do
                mkdir -p "$dir/candidates/java/$version"
            done
            ln -s 25.0.4-tem "$dir/candidates/java/current"
            cat > "$dir/bin/sdkman-init.sh" <<'SH'
printf 'init\n'
sdk() {
    printf 'sdk[%s] %s\n' "$#" "$*"
    if [ "$*" = "$SWITCH_AFTER" ]; then
        ln -sfn 8.10 "$SDKMAN_DIR/candidates/gradle/current" || return
    fi
    if [ "$*" = "$FAIL_AT" ]; then
        return 23
    fi
}
SH
            binary=$1
            shift
            printf '%s\n' "$ANSWER" | SDKMAN_DIR="$dir" "$binary" sdk-upgrade-all "$@"
            "#,
            "test",
            env!("CARGO_BIN_EXE_zc"),
        ])
        .args(args)
        .env("ANSWER", answer)
        .env("FAIL_AT", fail_at)
        .env("SWITCH_AFTER", switch_after)
        .env_remove("BASH_ENV")
        .output()
        .unwrap()
}

#[test]
fn dry_run_uses_the_requested_keep_count_without_loading_sdkman() {
    let output = run_sdk_upgrade_all(&["-n", "2"], "", "", "");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("\nSDK cleanup\n"), "{stdout}");
    assert!(stdout.contains("keep:    8.14, 8.13, 8.9\n"), "{stdout}");
    assert!(stdout.contains("remove:  8.12, 8.11, 8.10\n"), "{stdout}");
    assert!(stdout.contains("[dry-run] no changes made"), "{stdout}");
    assert!(!stdout.contains("$ sdk "), "{stdout}");
    assert!(!stdout.contains("init\n"), "{stdout}");
    assert!(!stdout.contains("[y/N]"), "{stdout}");
}

#[test]
fn keeps_versions_per_java_provider_and_major_and_preserves_an_older_current() {
    let output = run_sdk_upgrade_all(&["-n", "1"], "", "", "");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let java = concat!(
        "[java]\n  current: 25.0.4-tem\n",
        "  Java 25 (tem)\n    keep:    25.0.5.1+10-tem, 25.0.4-tem\n    remove:  25.0.5.1+2-tem\n",
        "  Java 25 (graalce)\n    keep:    25.0.2-graalce\n    remove:  none\n",
        "  Java 21 (tem)\n    keep:    21.0.12+1.1-tem\n    remove:  none\n",
        "  Java 17 (tem)\n    keep:    17.0.20-tem\n    remove:  none\n",
        "  Java 8 (amzn)\n    keep:    8.0.504-amzn\n    remove:  none\n",
    );
    assert!(stdout.contains(java), "{stdout}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("kept unsupported version '22.fx-zulu'"),
        "{stderr}"
    );
}

#[test]
fn shows_original_java_versions_in_the_confirmation_prompt() {
    let output = run_sdk_upgrade_all(&["1"], "n\nn", "", "");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("Remove java versions [25.0.5.1+2-tem]? [y/N]"),
        "{stdout}"
    );
    assert!(!stdout.contains("$ sdk uninstall"), "{stdout}");
}

#[test]
fn updates_sdkman_and_continues_uninstalling_after_a_failure() {
    let output = run_sdk_upgrade_all(&[], "y", "uninstall gradle 8.11", "");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("sdk[1] selfupdate\n\n$ sdk upgrade\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("sdk[1] upgrade\n\nSDK cleanup\n"),
        "{stdout}"
    );
    assert!(stdout.contains("\n[gradle]\n"), "{stdout}");
    assert!(
        stdout.contains("Remove gradle versions [8.11, 8.10]? [y/N]"),
        "{stdout}"
    );
    assert_eq!(
        stdout
            .lines()
            .filter_map(|line| {
                line.split_once("$ sdk ")
                    .or_else(|| line.split_once("sdk["))
                    .map(|(_, command)| command)
            })
            .collect::<Vec<_>>(),
        [
            "selfupdate",
            "1] selfupdate",
            "upgrade",
            "1] upgrade",
            "uninstall gradle 8.11",
            "3] uninstall gradle 8.11",
            "uninstall gradle 8.10",
            "3] uninstall gradle 8.10"
        ],
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("failed to uninstall gradle 8.11"),
        "{stderr}"
    );
}

#[test]
fn stops_removing_versions_when_the_current_link_changes() {
    let output = run_sdk_upgrade_all(&[], "y", "", "uninstall gradle 8.11");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("sdk[3] uninstall gradle 8.11"), "{stdout}");
    assert!(!stdout.contains("sdk[3] uninstall gradle 8.10"), "{stdout}");
    assert!(!stdout.contains("$ sdk uninstall gradle 8.10"), "{stdout}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("current link changed from 8.9 to 8.10"),
        "{stderr}"
    );
}

#[test]
fn invalid_keep_count_and_failed_upgrade_stop_before_cleanup() {
    let output = run_sdk_upgrade_all(&["0"], "y", "", "");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty(), "{output:?}");

    let output = run_sdk_upgrade_all(&[], "y", "upgrade", "");
    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        output.stdout,
        b"\n$ sdk selfupdate\ninit\nsdk[1] selfupdate\n\n$ sdk upgrade\ninit\nsdk[1] upgrade\n"
    );
}
