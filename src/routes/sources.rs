use crate::models::{IndexingConfig, Source, SourceConfig, SourceType};
use crate::state::AppState;
use askama::Template;
use axum::{
    extract::{Path, Query, State},
    response::Html,
    Form,
};
use chrono::Utc;
use serde::Deserialize;

#[derive(Template)]
#[template(path = "admin/sources/list.html")]
struct SourcesListTemplate {
    sources: Vec<Source>,
}

#[derive(Template)]
#[template(path = "admin/sources/new.html")]
struct NewSourceTemplate {}

#[derive(Template)]
#[template(path = "admin/sources/type_form.html")]
struct TypeFormTemplate {
    source_type: String,
}

#[derive(Deserialize)]
pub struct TypeQuery {
    #[serde(rename = "type")]
    source_type: String,
}

#[derive(Deserialize)]
pub struct CreateSourceForm {
    label: String,
    #[serde(rename = "type")]
    source_type: String,
    icon: Option<String>,
    // Type-specific fields
    path: Option<String>,
    recursive: Option<String>,
    file_types: Option<String>,
    connection: Option<String>,
    bucket: Option<String>,
    endpoint: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteForm {
    id: String,
}

pub async fn list(State(state): State<AppState>) -> Html<String> {
    let sources = state.sources.read().await;

    let template = SourcesListTemplate {
        sources: sources.clone(),
    };

    Html(template.render().unwrap())
}

pub async fn new_form() -> Html<String> {
    let template = NewSourceTemplate {};
    Html(template.render().unwrap())
}

pub async fn type_form(Query(query): Query<TypeQuery>) -> Html<String> {
    let template = TypeFormTemplate {
        source_type: query.source_type,
    };
    Html(template.render().unwrap())
}

pub async fn create(
    State(state): State<AppState>,
    Form(form): Form<CreateSourceForm>,
) -> Html<String> {
    let id = format!("src_{}", uuid::Uuid::new_v4().to_string().split('-').next().unwrap());

    let source_type = match form.source_type.as_str() {
        "local_path" => SourceType::LocalPath,
        "postgres" => SourceType::Postgres,
        "s3" => SourceType::S3,
        "api" => SourceType::Api,
        _ => SourceType::LocalPath,
    };

    let config = match source_type {
        SourceType::LocalPath => SourceConfig::LocalPath {
            path: form.path.unwrap_or_default(),
            indexing: Some(IndexingConfig {
                recursive: form.recursive.unwrap_or_default() == "on",
                file_types: form
                    .file_types
                    .unwrap_or_default()
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect(),
            }),
        },
        SourceType::Postgres => SourceConfig::Postgres {
            connection: form.connection.unwrap_or_default(),
        },
        SourceType::S3 => SourceConfig::S3 {
            bucket: form.bucket.unwrap_or_default(),
            endpoint: form.endpoint,
            access_key: None,
            secret_key: None,
        },
        SourceType::Api => SourceConfig::Api {
            endpoint: form.endpoint.unwrap_or_default(),
            headers: None,
        },
    };

    let source = Source {
        id,
        source_type,
        label: form.label,
        icon: form.icon,
        config,
        enabled: true,
        created_at: Some(Utc::now()),
    };

    {
        let mut sources = state.sources.write().await;
        sources.push(source);
    }

    // Save to file
    let _ = state.save_sources().await;

    // Return updated list
    list(State(state)).await
}

pub async fn edit_form(State(state): State<AppState>, Path(id): Path<String>) -> Html<String> {
    let sources = state.sources.read().await;
    let _source = sources.iter().find(|s| s.id == id);

    // For MVP, return simple message
    Html("<div class='card'><p>Edit functionality coming soon</p></div>".to_string())
}

pub async fn delete(State(state): State<AppState>, Form(form): Form<DeleteForm>) -> Html<String> {
    {
        let mut sources = state.sources.write().await;
        sources.retain(|s| s.id != form.id);
    }

    // Save to file
    let _ = state.save_sources().await;

    // Return empty response (HTMX will handle removal)
    Html("".to_string())
}
