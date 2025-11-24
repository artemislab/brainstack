use crate::config::Config;
use crate::models::{Prompt, Provider, Source};
use crate::services::storage::Storage;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub storage: Arc<Storage>,
    pub sources: Arc<RwLock<Vec<Source>>>,
    pub prompts: Arc<RwLock<Vec<Prompt>>>,
    pub providers: Arc<RwLock<Vec<Provider>>>,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        // Initialize storage
        let storage = Arc::new(Storage::new(&config.database_url).await?);

        // Load sources from file
        let sources = Arc::new(RwLock::new(Self::load_sources(&config)?));

        // Load prompts from storage
        let prompts = Arc::new(RwLock::new(storage.get_all_prompts().await?));

        // Load providers from storage
        let providers = Arc::new(RwLock::new(storage.get_all_providers().await?));

        Ok(Self {
            config,
            storage,
            sources,
            prompts,
            providers,
        })
    }

    fn load_sources(config: &Config) -> anyhow::Result<Vec<Source>> {
        use std::fs;

        // Try to load sources from file
        if let Ok(content) = fs::read_to_string(&config.sources_config_path) {
            let sources_data: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(sources) = sources_data.get("sources") {
                Ok(serde_json::from_value(sources.clone())?)
            } else {
                Ok(Vec::new())
            }
        } else {
            Ok(Vec::new())
        }
    }

    pub async fn save_sources(&self) -> anyhow::Result<()> {
        use std::fs;

        let sources = self.sources.read().await;
        let sources_data = serde_json::json!({
            "sources": *sources
        });

        fs::create_dir_all("config")?;
        fs::write(
            &self.config.sources_config_path,
            serde_json::to_string_pretty(&sources_data)?,
        )?;

        Ok(())
    }
}
