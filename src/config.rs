use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub sources_config_path: String,
    pub redis_url: Option<String>,
    pub qdrant_url: Option<String>,
    pub minio_endpoint: Option<String>,
    pub minio_access_key: Option<String>,
    pub minio_secret_key: Option<String>,
    pub bot_name: Option<String>,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        // Try to load from config.json, otherwise use defaults
        let config_path = "config/config.json";

        if let Ok(content) = fs::read_to_string(config_path) {
            let mut config: Self = serde_json::from_str(&content)?;
            // Override with environment variables if present
            if let Ok(db_url) = std::env::var("DATABASE_URL") {
                config.database_url = db_url;
            }
            if let Ok(redis_url) = std::env::var("REDIS_URL") {
                config.redis_url = Some(redis_url);
            }
            if let Ok(qdrant_url) = std::env::var("QDRANT_URL") {
                config.qdrant_url = Some(qdrant_url);
            }
            if let Ok(minio_endpoint) = std::env::var("MINIO_ENDPOINT") {
                config.minio_endpoint = Some(minio_endpoint);
            }
            if let Ok(minio_key) = std::env::var("MINIO_ACCESS_KEY") {
                config.minio_access_key = Some(minio_key);
            }
            if let Ok(minio_secret) = std::env::var("MINIO_SECRET_KEY") {
                config.minio_secret_key = Some(minio_secret);
            }
            Ok(config)
        } else {
            // Default configuration from environment variables
            Ok(Self {
                database_url: std::env::var("DATABASE_URL")
                    .unwrap_or_else(|_| "sqlite://data/brainstack.db".to_string()),
                sources_config_path: "config/sources.json".to_string(),
                redis_url: std::env::var("REDIS_URL").ok(),
                qdrant_url: std::env::var("QDRANT_URL").ok(),
                minio_endpoint: std::env::var("MINIO_ENDPOINT").ok(),
                minio_access_key: std::env::var("MINIO_ACCESS_KEY").ok(),
                minio_secret_key: std::env::var("MINIO_SECRET_KEY").ok(),
                bot_name: None,
            })
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = "config/config.json";
        let content = serde_json::to_string_pretty(self)?;
        fs::write(config_path, content)?;
        Ok(())
    }
}
