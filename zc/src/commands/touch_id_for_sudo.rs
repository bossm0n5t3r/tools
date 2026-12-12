use crate::toggle::Toggle;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::{ErrorKind, Write},
    process::{Command, Stdio},
};

const SUDO_LOCAL: &str = "/etc/pam.d/sudo_local";
const TEMPLATE: &str = "/etc/pam.d/sudo_local.template";

pub fn run(toggle: Toggle) -> Result<()> {
    ensure!(cfg!(target_os = "macos"), "Touch ID requires macOS");
    let sudo = fs::read_to_string("/etc/pam.d/sudo")?;
    let template = fs::read_to_string(TEMPLATE).context(TEMPLATE)?;
    let original = match fs::read_to_string(SUDO_LOCAL) {
        Ok(content) => Some(content),
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => return Err(err).context(SUDO_LOCAL),
    };
    let state = match toggle {
        Toggle::Enable => "enabled",
        Toggle::Disable => "disabled",
    };
    if let Some(updated) = update_config(&sudo, &template, original.as_deref(), toggle)? {
        write_config(original.as_deref(), &updated)?;
        println!("Touch ID for sudo has been {state}.");
    } else {
        println!("Touch ID for sudo is already {state}.");
    }
    Ok(())
}

fn update_config(
    sudo: &str,
    template: &str,
    local: Option<&str>,
    toggle: Toggle,
) -> Result<Option<String>> {
    let mut included = false;
    for line in sudo.lines() {
        let rule = line.split_once('#').map_or(line, |(rule, _)| rule);
        let mut fields = rule.split_whitespace();
        if fields.next() != Some("auth") {
            continue;
        }
        let (Some(control), Some(module)) = (fields.next(), fields.next()) else {
            continue;
        };
        if control == "include" {
            included |= module == "sudo_local" && fields.next().is_none();
            continue;
        }
        let name = module.rsplit('/').next().unwrap_or_default();
        ensure!(
            name != "pam_tid.so" && !name.starts_with("pam_tid.so."),
            "Touch ID is configured directly in /etc/pam.d/sudo"
        );
    }
    ensure!(
        included,
        "Missing auth include sudo_local in /etc/pam.d/sudo"
    );

    // Accept only Apple's template or the same file with its last rule enabled.
    const RULE: &str = "#auth       sufficient     pam_tid.so\n";
    let header = template
        .strip_suffix(RULE)
        .context("Unexpected sudo_local template")?;
    ensure!(
        header.lines().all(|line| line.starts_with('#')) && header.ends_with('\n'),
        "Unexpected sudo_local template"
    );
    let enabled = format!("{header}{}", &RULE[1..]);
    let current = local.unwrap_or(template);
    ensure!(
        current == template || current == enabled,
        "Custom {SUDO_LOCAL} is unsupported"
    );
    match toggle {
        Toggle::Enable if current != enabled => Ok(Some(enabled)),
        Toggle::Disable if current != template => Ok(Some(template.to_owned())),
        _ => Ok(None),
    }
}

// lockf serializes zc writers. Compare the snapshot under the lock, then
// publish a complete file via rename (replacement) or link (create only).
const SAVE: &str = r#"
set -euo pipefail
file=$1
IFS= read -r -d '' original
IFS= read -r -d '' updated
test ! -L "$file"
tmp=$(/usr/bin/mktemp "$file.XXXXXX")
trap '/bin/rm -f "$tmp"' EXIT
if [ "$2" = existing ]; then
    test -f "$file"
    /bin/cp -p "$file" "$tmp"
    printf '%s' "$updated" > "$tmp"
    printf '%s' "$original" | /usr/bin/cmp -s - "$file"
    /bin/mv -f "$tmp" "$file"
else
    printf '%s' "$updated" > "$tmp"
    /bin/chmod 0444 "$tmp"
    test ! -e "$file"
    /bin/ln "$tmp" "$file"
fi
"#;

fn write_config(original: Option<&str>, updated: &str) -> Result<()> {
    let mut command = Command::new("/usr/bin/sudo");
    command.args([
        "/usr/bin/lockf",
        "-k",
        "/private/var/run/zc-sudo-local.lock",
    ]);
    save(&mut command, SUDO_LOCAL, original, updated)
}

fn save(command: &mut Command, file: &str, original: Option<&str>, updated: &str) -> Result<()> {
    let mode = if original.is_some() {
        "existing"
    } else {
        "new"
    };
    let original = original.unwrap_or_default();
    ensure!(
        !original.contains('\0') && !updated.contains('\0'),
        "Invalid NUL in PAM configuration"
    );

    let mut child = command
        .args(["/bin/bash", "-p", "-c", SAVE])
        .args([env!("CARGO_PKG_NAME"), file, mode])
        .stdin(Stdio::piped())
        .spawn()
        .context("Failed to start PAM configuration writer")?;

    // Both NUL terminators are required so a short write cannot publish a partial file.
    let mut input = child.stdin.take().context("Missing writer stdin")?;
    let sent = write!(input, "{original}\0{updated}\0");
    drop(input);
    let status = child.wait()?;
    ensure!(
        status.success(),
        "Failed to update {file} ({status}). Check permissions and concurrent changes."
    );
    sent.context("Failed to send PAM configuration")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUDO: &str = "auth\tinclude sudo_local # local rules\nauth required pam_opendirectory.so";
    const OFF: &str = "# Apple template\n#auth       sufficient     pam_tid.so\n";
    const ON: &str = "# Apple template\nauth       sufficient     pam_tid.so\n";

    #[test]
    fn toggles_only_the_template_rule() {
        let update = |local, toggle| update_config(SUDO, OFF, local, toggle).unwrap();
        assert_eq!(update(None, Toggle::Enable).as_deref(), Some(ON));
        assert_eq!(update(Some(OFF), Toggle::Enable).as_deref(), Some(ON));
        assert_eq!(update(Some(ON), Toggle::Disable).as_deref(), Some(OFF));
        assert_eq!(update(None, Toggle::Disable), None);
        assert_eq!(update(Some(ON), Toggle::Enable), None);
        assert_eq!(update(Some(OFF), Toggle::Disable), None);
    }

    #[test]
    fn rejects_direct_touch_id_rules_only_when_active() {
        for module in ["pam_tid.so", "/usr/lib/pam/pam_tid.so.2"] {
            let rule = format!("auth sufficient {module} # Touch ID");
            for action in [Toggle::Enable, Toggle::Disable] {
                assert!(update_config(&format!("{SUDO}\n{rule}"), OFF, Some(ON), action).is_err());
                assert!(update_config(&format!("#{rule}\n{SUDO}"), OFF, Some(ON), action).is_ok());
            }
        }
    }

    #[test]
    fn rejects_custom_configuration_before_writing() {
        for action in [Toggle::Enable, Toggle::Disable] {
            assert!(update_config("#auth include sudo_local", OFF, Some(ON), action).is_err());
            assert!(update_config(SUDO, ON, None, action).is_err());
            let custom = "auth sufficient /usr/lib/pam/pam_tid.so.2\n";
            assert!(update_config(SUDO, OFF, Some(custom), action).is_err());
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn save_rejects_conflicting_changes() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("zc-pam-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("sudo_local");
        let save_to = |path: &std::path::Path, original, updated| {
            let mut command = Command::new("/usr/bin/lockf");
            command.arg("-k").arg(dir.join("lock"));
            save(&mut command, path.to_str().unwrap(), original, updated)
        };
        let store = |original, updated| save_to(&file, original, updated);
        let initial = "# $HOME 'quoted' \\ test\n\n";
        store(None, initial).unwrap();
        assert!(store(None, "duplicate").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), initial);

        // The unprivileged test user cannot overwrite a read-only copy.
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        let before = fs::metadata(&file).unwrap();
        store(Some(initial), "changed").unwrap();
        let after = fs::metadata(&file).unwrap();
        assert_eq!(
            before.permissions().mode() & 0o7777,
            after.permissions().mode() & 0o7777
        );

        use std::os::unix::fs::MetadataExt;
        assert_eq!(before.uid(), after.uid());
        assert_eq!(before.gid(), after.gid());

        assert!(store(Some(initial), "stale").is_err());
        assert!(store(Some("changed"), "bad\0input").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "changed");
        std::thread::scope(|scope| {
            let first = scope.spawn(|| store(Some("changed"), "first"));
            let second = store(Some("changed"), "second");
            let first = first.join().unwrap();
            assert_ne!(first.is_ok(), second.is_ok());
            let winner = if first.is_ok() { "first" } else { "second" };
            assert_eq!(fs::read_to_string(&file).unwrap(), winner);
        });

        let target = dir.join("target");
        fs::write(&target, "target content").unwrap();
        let link = dir.join("sudo_local_link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(save_to(&link, Some("target content"), "changed").is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), "target content");

        fs::remove_dir_all(dir).unwrap();
    }
}
