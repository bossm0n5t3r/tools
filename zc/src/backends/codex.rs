use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

use anyhow::{Context, Result, bail};

const DEFAULT_MODEL: &str = "gpt-6.2-sol";

pub fn generate(prompt: &str, model: Option<&str>) -> Result<String> {
    run(exec_command(model), prompt)
}

pub fn review(prompt: &str, model: Option<&str>) -> Result<String> {
    let mut command = exec_command(model);
    command.arg("review");
    run(command, prompt)
}

fn exec_command(model: Option<&str>) -> Command {
    let model = model.unwrap_or(DEFAULT_MODEL);

    let mut command = Command::new("codex");

    command.args([
        "--ask-for-approval",
        "never",
        "exec",
        "--sandbox",
        "read-only",
        "--ephemeral",
        "--color",
        "never",
        "--model",
        model,
    ]);

    command
}

fn run(mut command: Command, prompt: &str) -> Result<String> {
    let mut child = command
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to execute codex")?;

    let mut stdin = child.stdin.take().context("Failed to open codex stdin")?;

    let (output, write_result) = thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(prompt.as_bytes()));
        let output = child.wait_with_output();
        (output, writer.join())
    });
    let output = output.context("Failed to read codex output")?;

    if !output.status.success() {
        bail!(
            "Codex failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    write_result
        .map_err(|_| anyhow::anyhow!("Codex prompt writer panicked"))?
        .context("Failed to write codex prompt")?;

    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
