use anyhow::Result;

pub struct LlmService {}

impl LlmService {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn generate(&self, _system_prompt: &str, user_message: &str) -> Result<String> {
        // For MVP, return a canned response
        // In production, this would call OpenAI/Claude/Ollama based on configuration

        Ok(format!(
            "This is a demo response to your question: \"{}\". \n\n\
            To enable real AI responses, please configure an LLM provider in the Admin > Providers section. \
            You can use OpenAI, Claude, Grok, or run Ollama locally.",
            user_message
        ))
    }

    pub async fn test_connection(&self, _provider: &str, _config: &str) -> Result<bool> {
        // For MVP, always return success
        // In production: actually test the provider connection
        Ok(true)
    }
}
