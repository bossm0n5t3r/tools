mod codex;

use anyhow::Result;
use clap::ValueEnum;

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum Backend {
    #[default]
    Codex,
}

impl Backend {
    pub fn generate(self, prompt: &str, model: Option<&str>) -> Result<String> {
        match self {
            Self::Codex => codex::generate(prompt, model),
        }
    }

    pub fn review(self, prompt: &str, model: Option<&str>) -> Result<String> {
        match self {
            Self::Codex => codex::review(prompt, model),
        }
    }
}
