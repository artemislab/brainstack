use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod models;
mod routes;
mod services;
mod state;

use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "brainstack=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = config::Config::load()?;

    // Initialize application state
    let state = AppState::new(config).await?;

    // Build the router
    let app = Router::new()
        // Admin routes
        .route("/", get(routes::admin::dashboard))
        .route("/admin", get(routes::admin::dashboard))
        .route("/admin/sources", get(routes::sources::list))
        .route("/admin/sources/new", get(routes::sources::new_form))
        .route("/admin/sources/form", get(routes::sources::type_form))
        .route("/admin/sources/create", post(routes::sources::create))
        .route("/admin/sources/edit/:id", get(routes::sources::edit_form))
        .route("/admin/sources/delete", post(routes::sources::delete))

        // Prompts routes
        .route("/admin/prompts", get(routes::prompts::list))
        .route("/admin/prompts/new", get(routes::prompts::new_form))
        .route("/admin/prompts/create", post(routes::prompts::create))
        .route("/admin/prompts/update", post(routes::prompts::update))

        // Providers routes
        .route("/admin/providers", get(routes::providers::page))
        .route("/admin/providers/save", post(routes::providers::save))
        .route("/admin/providers/test", post(routes::providers::test))

        // Infrastructure routes
        .route("/admin/infrastructure", get(routes::infrastructure::page))
        .route("/admin/infrastructure/check", post(routes::infrastructure::check))
        .route("/admin/infrastructure/provision", post(routes::infrastructure::provision))

        // Chat routes
        .route("/chat", get(routes::chat::page))
        .route("/chat/new", get(routes::chat::new_chat))
        .route("/chat/send", post(routes::chat::send))

        // API routes
        .route("/api/query", post(routes::api::query))

        // Static files
        .nest_service("/assets", ServeDir::new("assets"))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("🚀 BrainStack server starting on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
