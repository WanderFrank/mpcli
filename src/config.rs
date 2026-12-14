use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::theme::ColorTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FeedLayout {
    #[default]
    Columns,
    Stacked,
}

impl FeedLayout {
    pub fn toggle(self) -> Self {
        match self {
            Self::Columns => Self::Stacked,
            Self::Stacked => Self::Columns,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Columns => "колонки",
            Self::Stacked => "строки",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    /// Id фильтра ленты (`all` / `unread` / `read` / пользовательский).
    #[serde(default = "default_filter_id")]
    pub filter_id: String,
    #[serde(default)]
    pub feed_layout: FeedLayout,
    #[serde(default)]
    pub color_theme: ColorTheme,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: String::new(),
            access_token: String::new(),
            refresh_token: String::new(),
            filter_id: default_filter_id(),
            feed_layout: FeedLayout::Columns,
            color_theme: ColorTheme::Default,
        }
    }
}

fn default_filter_id() -> String {
    "all".into()
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config directory unavailable")]
    NoConfigDir,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    TomlSer(#[from] toml::ser::Error),
    #[error(transparent)]
    TomlDe(#[from] toml::de::Error),
}

impl Config {
    pub fn path() -> Result<PathBuf, ConfigError> {
        let dir = dirs::config_dir().ok_or(ConfigError::NoConfigDir)?.join("mpcli");
        Ok(dir.join("config.toml"))
    }

    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)?;
        let mut cfg: Self = toml::from_str(&text)?;
        if cfg.filter_id.is_empty() {
            cfg.filter_id = default_filter_id();
        }
        Ok(cfg)
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self)?;
        fs::write(&path, text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn is_logged_in(&self) -> bool {
        !self.host.is_empty() && !self.access_token.is_empty()
    }

    pub fn clear_tokens(&mut self) {
        self.access_token.clear();
        self.refresh_token.clear();
    }
}
