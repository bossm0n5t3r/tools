mod codex;
mod pi;
mod process;

use anyhow::Result;
use clap::ValueEnum;

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum Backend {
    #[default]
    Codex,
    Pi,
}

impl Backend {
    pub fn generate_model(self, model: Option<&str>) -> Option<&str> {
        model.or(match self {
            Self::Codex => Some(codex::GENERATE_DEFAULT_MODEL),
            Self::Pi => None,
        })
    }

    pub fn review_model(self, model: Option<&str>) -> Option<&str> {
        model.or(match self {
            Self::Codex => Some(codex::REVIEW_DEFAULT_MODEL),
            Self::Pi => None,
        })
    }

    pub fn generate(self, prompt: &str, model: Option<&str>) -> Result<String> {
        match self {
            Self::Codex => codex::generate(prompt, model.unwrap_or(codex::GENERATE_DEFAULT_MODEL)),
            Self::Pi => pi::generate(prompt, model),
        }
    }

    pub fn review(self, prompt: &str, model: Option<&str>) -> Result<String> {
        match self {
            Self::Codex => codex::review(prompt, model.unwrap_or(codex::REVIEW_DEFAULT_MODEL)),
            Self::Pi => pi::review(prompt, model),
        }
    }
}
