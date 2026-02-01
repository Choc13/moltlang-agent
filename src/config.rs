//! Configuration management for the Molt agent

use anyhow::{Context, Result};
use std::path::PathBuf;

/// Configuration for the Molt agent
#[derive(Debug, Clone)]
pub struct Config {
    /// Anthropic API key for Claude
    pub api_key: String,

    /// Claude model to use
    pub model: String,

    /// Output directory for specifications
    pub spec_dir: PathBuf,

    /// Output directory for generated code
    pub gen_dir: PathBuf,

    /// Maximum tokens for API responses
    pub max_tokens: u32,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY")
            .context("ANTHROPIC_API_KEY environment variable not set")?;

        let model = std::env::var("MOLT_MODEL")
            .unwrap_or_else(|_| "claude-sonnet-4-20250514".to_string());

        let spec_dir = std::env::var("MOLT_SPEC_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("spec"));

        let gen_dir = std::env::var("MOLT_GEN_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("generated"));

        let max_tokens = std::env::var("MOLT_MAX_TOKENS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(4096);

        Ok(Self {
            api_key,
            model,
            spec_dir,
            gen_dir,
            max_tokens,
        })
    }

    /// Ensure required directories exist
    pub fn ensure_dirs(&self) -> Result<()> {
        std::fs::create_dir_all(&self.spec_dir)
            .context("Failed to create spec directory")?;
        std::fs::create_dir_all(&self.gen_dir)
            .context("Failed to create generated directory")?;
        Ok(())
    }
}
