use crate::models::{Provider, ProviderType};
use crate::services::llm::LlmService;
use crate::state::AppState;
use askama::Template;
use axum::{extract::State, response::Html, Form};
use serde::Deserialize;

#[derive(Template)]
#[template(path = "admin/providers/page.html")]
struct ProvidersPageTemplate {
    providers: Vec<Provider>,
}

#[derive(Template)]
#[template(path = "admin/providers/status.html")]
struct StatusTemplate {
    success: bool,
    message: String,
}

#[derive(Deserialize)]
pub struct SaveProviderForm {
    provider: String,
    config: String,
}

#[derive(Deserialize)]
pub struct TestProviderForm {
    provider: String,
}

pub async fn page(State(state): State<AppState>) -> Html<String> {
    let providers = state.providers.read().await;

    let template = ProvidersPageTemplate {
        providers: providers.clone(),
    };

    Html(template.render().unwrap())
}

pub async fn save(
    State(state): State<AppState>,
    Form(form): Form<SaveProviderForm>,
) -> Html<String> {
    let provider_type = match form.provider.as_str() {
        "openai" => ProviderType::OpenAI,
        "claude" => ProviderType::Claude,
        "grok" => ProviderType::Grok,
        _ => ProviderType::Ollama,
    };

    let provider = Provider {
        name: provider_type,
        config: form.config,
        enabled: true,
    };

    {
        let mut providers = state.providers.write().await;
        // Remove existing provider of same type
        providers.retain(|p| format!("{}", p.name) != form.provider);
        providers.push(provider.clone());
    }

    // Save to storage
    let _ = state.storage.save_provider(&provider).await;

    let template = StatusTemplate {
        success: true,
        message: "Provider configuration saved successfully".to_string(),
    };

    Html(template.render().unwrap())
}

pub async fn test(
    State(_state): State<AppState>,
    Form(form): Form<TestProviderForm>,
) -> Html<String> {
    let llm_service = LlmService::new();

    let result = llm_service.test_connection(&form.provider, "").await;

    let template = StatusTemplate {
        success: result.is_ok(),
        message: if result.is_ok() {
            "Connection successful!".to_string()
        } else {
            format!("Connection failed: {}", result.unwrap_err())
        },
    };

    Html(template.render().unwrap())
}
