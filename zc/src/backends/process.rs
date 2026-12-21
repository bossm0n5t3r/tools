use anyhow::{Context, Result, bail};
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

pub(super) fn run_with_prompt(
    mut command: Command,
    prompt: &str,
    backend_name: &str,
) -> Result<String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(format!("Failed to execute {}", backend_name))?;

    let mut stdin = child
        .stdin
        .take()
        .with_context(|| format!("Failed to open {backend_name} stdin"))?;

    let (output, write_result) = thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(prompt.as_bytes()));
        let output = child.wait_with_output();
        (output, writer.join())
    });
    let output = output.context(format!("Failed to read {} output", backend_name))?;

    if !output.status.success() {
        bail!(
            "{} failed ({}): {}",
            backend_name,
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    write_result
        .map_err(|_| anyhow::anyhow!("{} prompt writer panicked", backend_name))?
        .context(format!("Failed to write {} prompt", backend_name))?;

    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
