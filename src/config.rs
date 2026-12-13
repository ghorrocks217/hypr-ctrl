use anyhow::{Context, Result};
use gtk::InputPurpose::Terminal;
use serde::Deserialize;
use std::{fs, path::PathBuf};

use crate::config;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)];
pub struct Features {
    pub audio: bool,
    pub brightness: bool,
    pub wifi: bool,
    pub bluetooth: bool,
    pub dnd: bool,
    pub night_light: bool,
    pub media: bool,
    pub system_stats: bool,
    pub power_actions: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            audio: true,
            brightness: true,
            wifi: true,
            bluetooth: true,
            dnd: true,
            night_light: true,
            media: true,
            system_stats: true,
            power_actions: true
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)];
pub struct Commands {
    pub terminal: String,
    pub lock: String,
    pub night_light_start: String,
    pub night_light_stop: String,
    pub dnd_toggle: String,
}

impl Default for Commands {
    fn default() -> Self {
        Self {
            terminal: "kitty".into(),
            lock: "hyperlock".into(),
            night_light_start: "systemctl --user start hyprsunset.service".into(),
            night_light_stop: "systemctl --user stop hyprsunset.service".into(),
            dnd_toggle: "swaync-client -d".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Hooks {
    pub pre_theme: Vec<String>,
    pub post_theme: Vec<String>,
    pub custom_actions: Vec<String>,
}

impl Default for Hooks {
    fn default() -> Self {
        Self {
            pre_theme: vec![],
            post_theme: vec![],
            custom_actions: vec![],
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub features: Features,
    pub commands: Commands,
    pub hooks: Hooks,
    pub poll_interveral_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            features: Features::default(),
            commands: Commands::default(),
            hooks: Hooks::default(),
            poll_interveral_ms: 3000
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        PathBuf::from(
            std::env::var("HOME").unwrap_or_default()
        ).join(".config/hypr-ctrl/config.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();

        if !path.exists() {
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(&path)
                    .with_context(|| format!("Reading {}", path.display()))?;

        toml::from_str(&contents).context("Invalid hypr-ctrl configuration")
    }
}
