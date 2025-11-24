use crate::state::AppState;
use askama::Template;
use axum::{extract::State, response::Html};

#[derive(Template)]
#[template(path = "admin/dashboard.html")]
struct DashboardTemplate {
    sources_count: usize,
    prompts_count: usize,
    providers_count: usize,
}

#[derive(Template)]
#[template(path = "admin/settings.html")]
struct SettingsTemplate {
    sources_count: usize,
    prompts_count: usize,
    providers_count: usize,
    bot_name: String,
}

pub async fn dashboard(State(state): State<AppState>) -> Html<String> {
    let sources = state.sources.read().await;
    let prompts = state.prompts.read().await;
    let providers = state.providers.read().await;

    // Get bot name from config or use default
    let bot_name = state.config.bot_name.clone()
        .unwrap_or_else(|| "Assistant".to_string());

    let template = SettingsTemplate {
        sources_count: sources.len(),
        prompts_count: prompts.len(),
        providers_count: providers.len(),
        bot_name,
    };

    Html(template.render().unwrap())
}
