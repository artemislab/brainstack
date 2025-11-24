use crate::models::{Prompt, PromptScope};
use crate::state::AppState;
use askama::Template;
use axum::{extract::State, response::Html, Form};
use chrono::Utc;
use serde::Deserialize;

#[derive(Template)]
#[template(path = "admin/prompts/list.html")]
struct PromptsListTemplate {
    prompts: Vec<Prompt>,
}

#[derive(Template)]
#[template(path = "admin/prompts/new.html")]
struct NewPromptTemplate {}

#[derive(Deserialize)]
pub struct CreatePromptForm {
    name: String,
    content: String,
    scope: String,
}

#[derive(Deserialize)]
pub struct UpdatePromptForm {
    id: String,
    name: String,
    content: String,
    scope: String,
}

pub async fn list(State(state): State<AppState>) -> Html<String> {
    let prompts = state.prompts.read().await;

    let template = PromptsListTemplate {
        prompts: prompts.clone(),
    };

    Html(template.render().unwrap())
}

pub async fn new_form() -> Html<String> {
    let template = NewPromptTemplate {};
    Html(template.render().unwrap())
}

pub async fn create(
    State(state): State<AppState>,
    Form(form): Form<CreatePromptForm>,
) -> Html<String> {
    let id = format!("prompt_{}", uuid::Uuid::new_v4().to_string().split('-').next().unwrap());

    let scope = match form.scope.as_str() {
        "chat" => PromptScope::Chat,
        _ => PromptScope::Global,
    };

    let prompt = Prompt {
        id,
        name: form.name,
        content: form.content,
        scope,
        created_at: Some(Utc::now()),
    };

    {
        let mut prompts = state.prompts.write().await;
        prompts.push(prompt.clone());
    }

    // Save to storage
    let _ = state.storage.save_prompt(&prompt).await;

    // Return updated list
    list(State(state)).await
}

pub async fn update(
    State(state): State<AppState>,
    Form(form): Form<UpdatePromptForm>,
) -> Html<String> {
    let scope = match form.scope.as_str() {
        "chat" => PromptScope::Chat,
        _ => PromptScope::Global,
    };

    {
        let mut prompts = state.prompts.write().await;
        if let Some(prompt) = prompts.iter_mut().find(|p| p.id == form.id) {
            prompt.name = form.name;
            prompt.content = form.content;
            prompt.scope = scope;
        }
    }

    // Return updated list
    list(State(state)).await
}
