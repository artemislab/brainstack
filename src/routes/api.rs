use crate::models::{ApiQueryRequest, ApiQueryResponse};
use crate::services::rag::RagService;
use crate::state::AppState;
use axum::{extract::State, Json};

pub async fn query(
    State(_state): State<AppState>,
    Json(request): Json<ApiQueryRequest>,
) -> Json<ApiQueryResponse> {
    let rag_service = RagService::new();

    let response = rag_service
        .api_query(&request.query)
        .await
        .unwrap_or_else(|e| ApiQueryResponse {
            answer: format!("Error: {}", e),
            sources: vec![],
            model_used: "error".to_string(),
        });

    Json(response)
}
