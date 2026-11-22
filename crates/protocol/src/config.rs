//! Development configuration loader for Humbled owner authentication (v0.5)
//!
//! Loads `[authentication]` section from TOML configuration file:
//! ```toml
//! [authentication]
//! mode = "visual-plus-totp"
//! totp_provider = "plaintext-development"
//! totp_seed = "JBSWY3DPEHPK3PXP..."
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::totp::decode_base32_seed;
use crate::HumbledConfigFile;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Configuration file not found at {0}")]
    NotFound(String),
    #[error("I/O error reading configuration: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid TOML format: {0}")]
    ParseError(#[from] toml::de::Error),
    #[error("Missing [authentication] configuration")]
    MissingAuthenticationSection,
    #[error("TOTP seed is required when mode is 'visual-plus-totp'")]
    MissingSeed,
    #[error("Invalid TOTP seed Base32 encoding: {0}")]
    InvalidSeed(String),
}

#[derive(Debug, Clone)]
pub struct DevelopmentConfig {
    pub path: PathBuf,
    pub mode: String,
    pub totp_provider: String,
    pub totp_seed_raw: Vec<u8>,
    pub totp_seed_b32: String,
}

impl DevelopmentConfig {
    /// Resolves the default configuration file location:
    /// 1. Path override if provided
    /// 2. HUMBLED_CONFIG environment variable
    /// 3. .humbled/config.toml (local workspace)
    /// 4. ~/.humbled/config.toml (user home)
    pub fn resolve_path(path_override: Option<&Path>) -> Option<PathBuf> {
        if let Some(p) = path_override {
            return Some(p.to_path_buf());
        }

        if let Ok(env_path) = std::env::var("HUMBLED_CONFIG") {
            if !env_path.trim().is_empty() {
                return Some(PathBuf::from(env_path.trim()));
            }
        }

        let local_path = PathBuf::from(".humbled").join("config.toml");
        if local_path.exists() {
            return Some(local_path);
        }

        let home_dir = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok();

        if let Some(home) = home_dir {
            let user_path = PathBuf::from(home).join(".humbled").join("config.toml");
            if user_path.exists() {
                return Some(user_path);
            }
            // Return user default even if it doesn't exist yet (for error reporting or provisioning)
            return Some(user_path);
        }

        None
    }

    /// Loads and validates configuration from the resolved path.
    pub fn load(path_override: Option<&Path>) -> Result<Self, ConfigError> {
        let path = Self::resolve_path(path_override)
            .ok_or_else(|| ConfigError::NotFound("No configuration path resolved".into()))?;

        if !path.exists() {
            return Err(ConfigError::NotFound(path.display().to_string()));
        }

        let content = fs::read_to_string(&path)?;
        let parsed = HumbledConfigFile::parse(&content)?;

        let mode = parsed.authentication.mode;
        let totp_provider = parsed.authentication.totp_provider;

        let seed_b32 = parsed
            .authentication
            .totp_seed
            .ok_or(ConfigError::MissingSeed)?;

        let raw_seed =
            decode_base32_seed(&seed_b32).map_err(|e| ConfigError::InvalidSeed(e.to_string()))?;

        Ok(Self {
            path,
            mode,
            totp_provider,
            totp_seed_raw: raw_seed,
            totp_seed_b32: seed_b32,
        })
    }

    /// Redacted string for safe diagnostics logging (never logs active secrets).
    pub fn redacted_summary(&self) -> String {
        format!(
            "path: {}, mode: {}, provider: {}, seed_bytes: {}",
            self.path.display(),
            self.mode,
            self.totp_provider,
            self.totp_seed_raw.len()
        )
    }
}
