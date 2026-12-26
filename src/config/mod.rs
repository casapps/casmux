use crate::UiMode;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ui: UiSettings,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub mode: Option<UiMode>,
}

impl Settings {
    pub fn load() -> Result<Self> {
        let path = config_path()?;
        if !path.is_file() {
            return Ok(Self::default());
        }
        let source = fs::read_to_string(&path)
            .with_context(|| format!("reading config from {}", path.display()))?;
        toml::from_str(&source).with_context(|| format!("parsing config at {}", path.display()))
    }
}

pub fn config_path() -> Result<PathBuf> {
    Ok(crate::platform::config_dir()?.join("config.toml"))
}
