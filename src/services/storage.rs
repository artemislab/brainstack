use crate::models::{Prompt, PromptScope, Provider, ProviderType};
use anyhow::Result;
use chrono::Utc;

pub struct Storage {
    // For MVP, we'll use in-memory storage
    // In production, this would use SQLx with Postgres/SQLite
}

impl Storage {
    pub async fn new(_database_url: &str) -> Result<Self> {
        // For MVP, we'll skip database setup
        // In production:
        // let pool = SqlxPool::connect(database_url).await?;
        // Run migrations
        Ok(Self {})
    }

    pub async fn get_all_prompts(&self) -> Result<Vec<Prompt>> {
        // For MVP, return default prompts
        Ok(vec![
            Prompt {
                id: "default".to_string(),
                name: "Default RAG Prompt".to_string(),
                content: "You are a helpful assistant. Answer the question based on the provided context. If you don't know the answer, say so.".to_string(),
                scope: PromptScope::Chat,
                created_at: Some(Utc::now()),
            },
        ])
    }

    pub async fn get_all_providers(&self) -> Result<Vec<Provider>> {
        // For MVP, return empty list
        Ok(vec![])
    }

    pub async fn save_prompt(&self, _prompt: &Prompt) -> Result<()> {
        // For MVP, this is a no-op
        // In production: INSERT INTO prompts ...
        Ok(())
    }

    pub async fn save_provider(&self, _provider: &Provider) -> Result<()> {
        // For MVP, this is a no-op
        Ok(())
    }
}
