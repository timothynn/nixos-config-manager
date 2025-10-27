use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub nixos_dir: PathBuf,
    pub auto_commit: bool,
    pub default_template: String,
    pub git: GitConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GitConfig {
    pub enabled: bool,
    pub auto_push: bool,
    pub remote: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nixos_dir: PathBuf::from("/etc/nixos"),
            auto_commit: true,
            default_template: "minimal".to_string(),
            git: GitConfig {
                enabled: true,
                auto_push: false,
                remote: None,
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if !config_path.exists() {
            let config = Config::default();
            config.save()?;
            return Ok(config);
        }
        
        let contents = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;
        
        let config: Config = toml::from_str(&contents)
            .context("Failed to parse config file")?;
        
        Ok(config)
    }
    
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create config directory")?;
        }
        
        let contents = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;
        
        fs::write(&config_path, contents)
            .context("Failed to write config file")?;
        
        Ok(())
    }
    
    fn config_path() -> Result<PathBuf> {
        let home = std::env::var("HOME")
            .context("HOME environment variable not set")?;
        
        Ok(PathBuf::from(home).join(".config/ncm/config.toml"))
    }
}
