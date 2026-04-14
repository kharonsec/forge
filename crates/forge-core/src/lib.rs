use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct ForgeConfig {
    pub project: Option<ProjectConfig>,
    pub dev: Option<DevConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectConfig {
    pub name: String,
    pub r#type: String,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct DevConfig {
    pub services: Option<Vec<String>>,
    #[serde(flatten)]
    pub services_map: HashMap<String, ServiceConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ServiceConfig {
    pub cmd: String,
    pub port: Option<u16>,
    pub depends_on: Option<Vec<String>>,
    pub env: Option<HashMap<String, String>>,
}

pub fn load_config() -> Result<ForgeConfig> {
    let path = PathBuf::from("forge.toml");
    if path.exists() {
        let contents = fs::read_to_string(path)?;
        let config: ForgeConfig = toml::from_str(&contents)?;
        Ok(config)
    } else {
        Ok(ForgeConfig::default())
    }
}
