use crate::models::{ApiQueryResponse, ChatMessage, MessageRole};
use crate::services::llm::LlmService;
use anyhow::Result;
use chrono::Utc;

pub struct RagService {
    llm: LlmService,
}

impl RagService {
    pub fn new() -> Self {
        Self {
            llm: LlmService::new(),
        }
    }

    pub async fn query(&self, question: &str, prompt_content: Option<&str>) -> Result<ChatMessage> {
        // For MVP, we'll skip vector search and just pass to LLM
        // In production:
        // 1. Embed the question
        // 2. Search vector store for relevant chunks
        // 3. Build context from chunks
        // 4. Pass to LLM with prompt

        let system_prompt = prompt_content.unwrap_or(
            "You are a helpful assistant. Answer questions to the best of your ability.",
        );

        let answer = self.llm.generate(system_prompt, question).await?;

        Ok(ChatMessage {
            role: MessageRole::Assistant,
            content: answer,
            sources: Some(vec!["[Demo Mode - No sources indexed yet]".to_string()]),
            timestamp: Utc::now(),
        })
    }

    pub async fn api_query(&self, query: &str) -> Result<ApiQueryResponse> {
        let message = self.query(query, None).await?;

        Ok(ApiQueryResponse {
            answer: message.content,
            sources: message.sources.unwrap_or_default(),
            model_used: "demo".to_string(),
        })
    }
}
