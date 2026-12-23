#![cfg(unix)]

use std::process::{Command, Output};

fn run(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(
            r#"
            set -eu
            dir=$(mktemp -d)
            trap 'rm -rf "$dir"' EXIT
            cd "$dir"
            : > git.log
            if [ "${NO_GRADLE:-0}" != 1 ]; then
                printf '%s\n' "${VERSION_LINE:-version=0.5.0}" > gradle.properties
            fi
            if [ "${NO_GRADLEW:-0}" != 1 ]; then
                cat > gradlew <<'SH'
#!/bin/sh
printf 'gradlew: %s\n' "$*" >> git.log
if [ "${GRADLE_FAIL:-0}" = 1 ]; then
    printf 'gradle failed\n' >&2
    exit 1
fi
printf 'name: test\n'
if [ "${GRADLE_NO_VERSION:-0}" != 1 ]; then
    printf 'version: %s\n' "${GRADLE_VERSION:-0.5.0}"
fi
SH
                chmod +x gradlew
            fi
            cat > gradle <<'SH'
#!/bin/sh
printf 'gradle-bin: %s\n' "$*" >> git.log
printf 'name: test\nversion: %s\n' "${GRADLE_BIN_VERSION:-0.6.0}"
SH
            chmod +x gradle
            cat > git <<'SH'
#!/bin/sh
printf '%s\n' "$*" >> git.log
case "$1" in
    rev-parse)
        case "$2" in
            --show-toplevel) pwd ;;
            --quiet) exit "${LOCAL_TAG_EXISTS:-1}" ;;
            HEAD) printf '%s\n' "${HEAD_SHA:-aaa}" ;;
        esac
        ;;
    status)
        printf '%s' "${STATUS_OUT:-}"
        if [ "${HIDDEN_UNTRACKED:-0}" = 1 ] && [ "${3:-}" = --untracked-files=all ]; then
            printf '?? draft.txt\n'
        fi
        ;;
    symbolic-ref)
        if [ "${DETACHED:-0}" = 1 ]; then
            exit 128
        fi
        printf '%s\n' "${BRANCH:-master}"
        ;;
    remote) printf '%s\n' "${PUSH_URLS:-push.example/repo}" ;;
    ls-remote)
        if [ "$2" = --get-url ]; then
            printf '%s\n' "$4"
            exit 0
        fi
        if [ "${NO_REMOTE_MASTER:-0}" != 1 ]; then
            printf '%s\trefs/heads/master\n' "${REMOTE_SHA:-aaa}"
        fi
        printf '%s\n' "${LS_REMOTE_OUT:-}"
        ;;
    for-each-ref) printf '%s\n' '2026-02-06 09:08:07 +0900' ;;
    tag)
        if [ "$2" = -d ]; then
            if [ "${FAIL_TAG_DELETE:-0}" = 1 ]; then
                printf 'cannot lock ref\n' >&2
                exit 1
            fi
            printf 'deleted\n' >> git.log
        else
            printf 'committer=%s\n' "${GIT_COMMITTER_DATE-}" >> git.log
            if [ "${FAIL_TAG:-0}" = 1 ]; then
                printf 'tag failed\n' >&2
                exit 1
            fi
        fi
        ;;
    push)
        if [ "${FAIL_PUSH:-0}" = 1 ]; then
            printf 'push rejected\n' >&2
            exit 1
        fi
        ;;
    *)
        printf 'unexpected git call: %s\n' "$*" >&2
        exit 99
        ;;
esac
SH
            chmod +x git
            binary=$1
            shift
            set +e
            PATH="$dir:/usr/bin:/bin" "$binary" "$@"
            status=$?
            set -e
            printf '\n-- git.log --\n'
            cat git.log
            exit "$status"
            "#,
        )
        .arg("test")
        .arg(env!("CARGO_BIN_EXE_zc"))
        .args(args);

    for &(key, value) in envs {
        command.env(key, value);
    }

    command.output().unwrap()
}

fn split(output: &Output) -> (String, String) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let (program, log) = stdout.split_once("\n-- git.log --\n").unwrap();
    (program.to_owned(), log.to_owned())
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn creates_and_pushes_annotated_tag_with_requested_time() {
    let output = run(&["tag-release", "09:08:07"], &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");

    let (program, log) = split(&output);
    assert_eq!(
        program,
        "Created v0.5.0 at 2026-02-06 09:08:07 +0900\nPushed v0.5.0 to origin\n"
    );

    let date = Command::new("date").arg("+%Y-%m-%d").output().unwrap();
    let date = String::from_utf8(date.stdout).unwrap();
    let expected_log = format!(
        "rev-parse --show-toplevel\n\
         gradlew: -q properties\n\
         status --porcelain --untracked-files=all\n\
         symbolic-ref --quiet --short HEAD\n\
         rev-parse --quiet --verify refs/tags/v0.5.0\n\
         rev-parse HEAD\n\
         remote get-url --push --all -- origin\n\
         ls-remote --get-url -- push.example/repo\n\
         ls-remote --refs -- push.example/repo refs/heads/master refs/tags/v0.5.0\n\
         tag -a v0.5.0 -m v0.5.0 aaa\n\
         committer={} 09:08:07\n\
         for-each-ref --format=%(taggerdate:iso) refs/tags/v0.5.0\n\
         push --no-follow-tags -- origin refs/tags/v0.5.0\n",
        date.trim()
    );
    assert_eq!(log, expected_log);
}

#[test]
fn no_push_skips_remote_checks_and_prints_push_command() {
    let output = run(&["tag-release", "--no-push", "--remote", "upstream"], &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");

    let (program, log) = split(&output);
    assert_eq!(
        program,
        "Created v0.5.0 at 2026-02-06 09:08:07 +0900\n\
         Push with: git push --no-follow-tags -- upstream refs/tags/v0.5.0\n"
    );
    assert_eq!(
        log,
        "rev-parse --show-toplevel\n\
         gradlew: -q properties\n\
         status --porcelain --untracked-files=all\n\
         symbolic-ref --quiet --short HEAD\n\
         rev-parse --quiet --verify refs/tags/v0.5.0\n\
         rev-parse HEAD\n\
         tag -a v0.5.0 -m v0.5.0 aaa\n\
         committer=\n\
         for-each-ref --format=%(taggerdate:iso) refs/tags/v0.5.0\n"
    );
}

#[test]
fn falls_back_to_gradle_when_wrapper_is_missing() {
    let output = run(&["tag-release", "--no-push"], &[("NO_GRADLEW", "1")]);
    assert!(output.status.success(), "{output:?}");

    let (program, log) = split(&output);
    assert!(program.contains("Created v0.6.0 at"), "{program}");
    assert_eq!(
        log.lines().take(2).collect::<Vec<_>>(),
        ["rev-parse --show-toplevel", "gradle-bin: -q properties"]
    );
    assert!(!log.contains("gradlew"));
}

#[test]
fn version_override_skips_version_source() {
    let output = run(
        &["tag-release", "--version", "0.9.0", "--no-push"],
        &[("GRADLE_FAIL", "1")],
    );
    assert!(output.status.success(), "{output:?}");

    let (program, log) = split(&output);
    assert!(program.contains("Created v0.9.0 at"), "{program}");
    assert!(!log.contains("gradlew"), "{log}");
    assert!(!log.contains("gradle-bin"), "{log}");
    assert!(log.contains("tag -a v0.9.0 -m v0.9.0 aaa\n"), "{log}");
}

#[test]
fn rejects_invalid_version_override() {
    let output = run(&["tag-release", "--version", "0.9 0"], &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Invalid version: \"0.9 0\""));
    let (_, log) = split(&output);
    assert!(!log.contains("gradlew"), "{log}");
}

#[test]
fn reports_gradle_failure() {
    let output = run(&["tag-release"], &[("GRADLE_FAIL", "1")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("-q properties failed: gradle failed"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn rejects_unspecified_gradle_version() {
    let output = run(&["tag-release"], &[("GRADLE_VERSION", "unspecified")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Project version is unspecified"));
}

#[test]
fn rejects_missing_gradle_version_output() {
    let output = run(&["tag-release"], &[("GRADLE_NO_VERSION", "1")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("Could not read project version from Gradle properties output")
    );
}

#[test]
fn rejects_dirty_work_tree() {
    let output = run(&["tag-release"], &[("STATUS_OUT", " M file\n")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Working tree has uncommitted changes"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn rejects_non_master_branch() {
    let output = run(&["tag-release"], &[("BRANCH", "dev")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Not on master: dev"));
}

#[test]
fn rejects_detached_head() {
    let output = run(&["tag-release"], &[("DETACHED", "1")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("HEAD is detached"));
}

#[test]
fn rejects_existing_local_tag() {
    let output = run(&["tag-release"], &[("LOCAL_TAG_EXISTS", "0")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Tag already exists locally: v0.5.0"));
    let (_, log) = split(&output);
    assert!(!log.contains("ls-remote"));
}

#[test]
fn rejects_existing_remote_tag() {
    let output = run(
        &["tag-release"],
        &[("LS_REMOTE_OUT", "deadbeef\trefs/tags/v0.5.0")],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Tag already exists on the push target: v0.5.0"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn ignores_other_remote_tags_with_the_same_prefix() {
    let output = run(
        &["tag-release"],
        &[("LS_REMOTE_OUT", "deadbeef\trefs/tags/v0.5.0-rc.1")],
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn rejects_head_not_matching_push_target_master() {
    let output = run(
        &["tag-release"],
        &[("HEAD_SHA", "aaa"), ("REMOTE_SHA", "bbb")],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("HEAD does not match the push target's master branch"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn rejects_missing_remote_master_branch() {
    let output = run(
        &["tag-release"],
        &[
            ("NO_REMOTE_MASTER", "1"),
            ("LS_REMOTE_OUT", "aaa\trefs/tags/master"),
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Push target has no refs/heads/master branch"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn rejects_multiple_push_urls_before_creating_tag() {
    let output = run(
        &["tag-release"],
        &[("PUSH_URLS", "push.example/repo\nother.example/repo")],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Expected one push URL for origin"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
    assert!(!log.contains("push --no-follow-tags"));
}

#[test]
fn rejects_untracked_files_even_when_status_config_hides_them() {
    let output = run(&["tag-release", "--no-push"], &[("HIDDEN_UNTRACKED", "1")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Working tree has uncommitted changes"));
    let (_, log) = split(&output);
    assert!(!log.contains("tag -a"));
}

#[test]
fn removes_local_tag_when_push_fails() {
    let output = run(&["tag-release"], &[("FAIL_PUSH", "1")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Push failed; removed local tag v0.5.0"));
    let (_, log) = split(&output);
    assert!(log.contains("tag -d v0.5.0\ndeleted\n"), "{log}");
}

#[test]
fn reports_when_push_and_local_tag_cleanup_both_fail() {
    let output = run(
        &["tag-release"],
        &[("FAIL_PUSH", "1"), ("FAIL_TAG_DELETE", "1")],
    );
    assert_eq!(output.status.code(), Some(1));
    let error = stderr(&output);
    assert!(error.contains("Push failed; could not remove local tag v0.5.0"));
    assert!(error.contains("cannot lock ref"));
}

#[test]
fn gradle_properties_source_reads_version_file() {
    let output = run(
        &[
            "tag-release",
            "--version-source",
            "gradle-properties",
            "--no-push",
        ],
        &[("GRADLE_FAIL", "1")],
    );
    assert!(output.status.success(), "{output:?}");

    let (program, log) = split(&output);
    assert!(program.contains("Created v0.5.0 at"), "{program}");
    assert!(!log.contains("gradlew"), "{log}");
    assert!(!log.contains("gradle-bin"), "{log}");
}

#[test]
fn rejects_missing_gradle_properties() {
    let output = run(
        &["tag-release", "--version-source", "gradle-properties"],
        &[("NO_GRADLE", "1")],
    );
    assert_eq!(output.status.code(), Some(1));
    let error = stderr(&output);
    assert!(error.contains("Failed to read"), "{error}");
    assert!(error.contains("gradle.properties"), "{error}");
}

#[test]
fn rejects_missing_or_invalid_gradle_version() {
    for (line, expected) in [
        ("version=", "Could not read version"),
        ("version=0.5.0 beta", "Invalid version"),
    ] {
        let output = run(
            &["tag-release", "--version-source", "gradle-properties"],
            &[("VERSION_LINE", line)],
        );
        assert_eq!(output.status.code(), Some(1), "{line}");
        let error = stderr(&output);
        assert!(error.contains(expected), "{line}: {error}");
    }
}
