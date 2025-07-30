use serde::{Deserialize, Serialize};
use std::fs;
use anyhow::Result;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DatabaseConfig {
    pub server: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub trust_cert: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OutputConfig {
    pub dir: String,
    pub formats: Vec<String>,
}

impl Config {
    pub fn from_file(path: &str) -> Result<Self> {
        let contents = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database: DatabaseConfig {
                server: "localhost".to_string(),
                port: 1433,
                database: "TestDB".to_string(),
                username: "sa".to_string(),
                password: "SqlServer2022!".to_string(),
                trust_cert: true,
            },
            output: OutputConfig {
                dir: "output".to_string(),
                formats: vec!["json".to_string(), "markdown".to_string(), "plantuml".to_string()],
            },
        }
    }
}