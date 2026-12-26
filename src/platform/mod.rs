use anyhow::{Context, Result};
use std::{env, path::PathBuf};

pub fn config_dir() -> Result<PathBuf> {
    platform_dir("config")
}

pub fn data_dir() -> Result<PathBuf> {
    platform_dir("data")
}

pub fn cache_dir() -> Result<PathBuf> {
    platform_dir("cache")
}

fn platform_dir(kind: &str) -> Result<PathBuf> {
    let path = if cfg!(target_os = "windows") {
        let base = if kind == "config" {
            env::var_os("APPDATA")
        } else {
            env::var_os("LOCALAPPDATA")
        };
        PathBuf::from(base.context("resolving the user application directory")?)
            .join("casapps")
            .join("casmux")
            .join(kind)
    } else if cfg!(target_os = "macos") {
        let home = env::var_os("HOME").context("HOME is not set")?;
        let base = PathBuf::from(home).join("Library");
        match kind {
            "config" | "data" => base.join("Application Support/casapps/casmux").join(kind),
            "cache" => base.join("Caches/casapps/casmux"),
            _ => base.join("Logs/casapps/casmux"),
        }
    } else {
        let home = env::var_os("HOME").context("HOME is not set")?;
        let (variable, fallback) = match kind {
            "config" => ("XDG_CONFIG_HOME", PathBuf::from(&home).join(".config")),
            "data" => ("XDG_DATA_HOME", PathBuf::from(&home).join(".local/share")),
            "cache" => ("XDG_CACHE_HOME", PathBuf::from(&home).join(".cache")),
            _ => ("XDG_STATE_HOME", PathBuf::from(&home).join(".local/state")),
        };
        let root = PathBuf::from(env::var_os(variable).unwrap_or(fallback.into_os_string()))
            .join(env!("APP_INTERNAL_ORG"))
            .join(env!("APP_INTERNAL_NAME"));
        if kind == "logs" {
            root.join("logs")
        } else {
            root
        }
    };
    Ok(path)
}
