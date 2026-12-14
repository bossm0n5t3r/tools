use std::process::Command;

use anyhow::Result;

pub fn run() -> Result<()> {
    let brew_args: &[&[&str]] = &[
        &["update-reset"],
        &["update"],
        &["upgrade", "--greedy"],
        &["autoremove"],
        &["cleanup"],
        &["doctor"],
    ];

    for &args in brew_args {
        let status = Command::new("brew").args(args).status()?;

        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }
    }

    Ok(())
}
