use crate::state::AppState;
use askama::Template;
use axum::{extract::State, response::Html};

#[derive(Template)]
#[template(path = "admin/infrastructure/page.html")]
struct InfrastructurePageTemplate {}

#[derive(Template)]
#[template(path = "admin/infrastructure/status.html")]
struct StatusTemplate {
    services: Vec<ServiceStatus>,
}

struct ServiceStatus {
    name: String,
    status: String,
    available: bool,
}

pub async fn page(State(_state): State<AppState>) -> Html<String> {
    let template = InfrastructurePageTemplate {};
    Html(template.render().unwrap())
}

pub async fn check(State(state): State<AppState>) -> Html<String> {
    let mut services = Vec::new();

    // Check PostgreSQL
    let postgres_status = check_postgres(&state).await;
    services.push(postgres_status);

    // Check Redis
    let redis_status = check_redis(&state).await;
    services.push(redis_status);

    // Check Qdrant (vector database)
    let qdrant_status = check_qdrant(&state).await;
    services.push(qdrant_status);

    // Check Minio
    let minio_status = check_minio(&state).await;
    services.push(minio_status);

    let template = StatusTemplate { services };
    Html(template.render().unwrap())
}

async fn check_postgres(state: &AppState) -> ServiceStatus {
    // PostgreSQL is available if we can connect to storage
    match state.storage.get_all_prompts().await {
        Ok(_) => ServiceStatus {
            name: "PostgreSQL".to_string(),
            status: "Connected".to_string(),
            available: true,
        },
        Err(_) => ServiceStatus {
            name: "PostgreSQL".to_string(),
            status: "Connection failed".to_string(),
            available: false,
        },
    }
}

async fn check_redis(state: &AppState) -> ServiceStatus {
    match &state.config.redis_url {
        Some(url) => {
            // Try to connect to Redis using async connection
            match redis::Client::open(url.as_str()) {
                Ok(client) => match client.get_multiplexed_async_connection().await {
                    Ok(_) => ServiceStatus {
                        name: "Redis".to_string(),
                        status: "Connected".to_string(),
                        available: true,
                    },
                    Err(_) => ServiceStatus {
                        name: "Redis".to_string(),
                        status: "Connection failed".to_string(),
                        available: false,
                    },
                },
                Err(_) => ServiceStatus {
                    name: "Redis".to_string(),
                    status: "Invalid configuration".to_string(),
                    available: false,
                },
            }
        }
        None => ServiceStatus {
            name: "Redis".to_string(),
            status: "Not configured".to_string(),
            available: false,
        },
    }
}

async fn check_qdrant(state: &AppState) -> ServiceStatus {
    match &state.config.qdrant_url {
        Some(url) => {
            // Try to connect to Qdrant
            let client = reqwest::Client::new();
            match client.get(format!("{}/collections", url)).send().await {
                Ok(response) if response.status().is_success() => ServiceStatus {
                    name: "Qdrant".to_string(),
                    status: "Connected".to_string(),
                    available: true,
                },
                _ => ServiceStatus {
                    name: "Qdrant".to_string(),
                    status: "Connection failed".to_string(),
                    available: false,
                },
            }
        }
        None => ServiceStatus {
            name: "Qdrant".to_string(),
            status: "Not configured".to_string(),
            available: false,
        },
    }
}

async fn check_minio(state: &AppState) -> ServiceStatus {
    match &state.config.minio_endpoint {
        Some(endpoint) => {
            // Try to connect to Minio
            let client = reqwest::Client::new();
            match client.get(format!("{}/minio/health/live", endpoint)).send().await {
                Ok(response) if response.status().is_success() => ServiceStatus {
                    name: "Minio".to_string(),
                    status: "Connected".to_string(),
                    available: true,
                },
                _ => ServiceStatus {
                    name: "Minio".to_string(),
                    status: "Connection failed".to_string(),
                    available: false,
                },
            }
        }
        None => ServiceStatus {
            name: "Minio".to_string(),
            status: "Not configured".to_string(),
            available: false,
        },
    }
}

pub async fn provision(State(_state): State<AppState>) -> Html<String> {
    // For MVP, return instructions
    Html(
        r#"
        <div class="card">
            <h4>Docker Compose Generation</h4>
            <p>A docker-compose.yml file has been provided in the project root.</p>
            <p>Run: <code>docker-compose up -d</code> to start all services.</p>
        </div>
        "#
        .to_string(),
    )
}
