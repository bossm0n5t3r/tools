use std::process::Command;

use crate::backends::Backend::Codex;
use crate::backends::process::run_with_prompt;
use anyhow::Result;

pub const GENERATE_DEFAULT_MODEL: &str = "gpt-6.3-astra";
pub const REVIEW_DEFAULT_MODEL: &str = "gpt-6.2-sol";

pub fn generate(prompt: &str, model: &str) -> Result<String> {
    run(exec_command(model), prompt)
}

pub fn review(prompt: &str, model: &str) -> Result<String> {
    let mut command = exec_command(model);
    command.arg("review");
    run(command, prompt)
}

fn exec_command(model: &str) -> Command {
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
    command.arg("-");
    run_with_prompt(command, prompt, format!("{:?}", Codex).as_str())
}
