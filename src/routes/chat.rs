use crate::models::{ChatMessage, ChatRequest, MessageRole};
use crate::services::rag::RagService;
use crate::state::AppState;
use askama::Template;
use axum::{extract::State, response::Html, Form};
use chrono::Utc;

#[derive(Template)]
#[template(path = "chat/page.html")]
struct ChatPageTemplate {
    prompts: Vec<PromptOption>,
}

struct PromptOption {
    id: String,
    name: String,
}

#[derive(Template)]
#[template(path = "chat/messages.html")]
struct MessagesTemplate {
    user_message: ChatMessage,
    assistant_message: ChatMessage,
}

pub async fn page(State(state): State<AppState>) -> Html<String> {
    let prompts = state.prompts.read().await;

    let prompt_options: Vec<PromptOption> = prompts
        .iter()
        .map(|p| PromptOption {
            id: p.id.clone(),
            name: p.name.clone(),
        })
        .collect();

    let template = ChatPageTemplate {
        prompts: prompt_options,
    };

    Html(template.render().unwrap())
}

pub async fn new_chat(State(state): State<AppState>) -> Html<String> {
    // For now, just redirect to the main chat page
    // Later we'll create a new session
    page(State(state)).await
}

pub async fn send(
    State(state): State<AppState>,
    Form(request): Form<ChatRequest>,
) -> Html<String> {
    // Get the prompt content if specified
    let prompt_content = if let Some(prompt_id) = &request.prompt_id {
        let prompts = state.prompts.read().await;
        prompts
            .iter()
            .find(|p| &p.id == prompt_id)
            .map(|p| p.content.clone())
    } else {
        None
    };

    // Create user message
    let user_message = ChatMessage {
        role: MessageRole::User,
        content: request.question.clone(),
        sources: None,
        timestamp: Utc::now(),
    };

    // Process the query through RAG
    let rag_service = RagService::new();
    let assistant_message = rag_service
        .query(&request.question, prompt_content.as_deref())
        .await
        .unwrap_or_else(|e| ChatMessage {
            role: MessageRole::Assistant,
            content: format!("Error processing query: {}", e),
            sources: None,
            timestamp: Utc::now(),
        });

    let template = MessagesTemplate {
        user_message,
        assistant_message,
    };

    Html(template.render().unwrap())
}
