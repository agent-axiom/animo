use animo_core::CapabilitiesResponse;
use axum::{extract::State, Json};

use crate::app::AppState;

#[utoipa::path(
    get,
    path = "/v1/capabilities",
    responses((status = 200, description = "Runtime capabilities", body = CapabilitiesResponse))
)]
pub async fn capabilities(State(state): State<AppState>) -> Json<CapabilitiesResponse> {
    Json(CapabilitiesResponse {
        service: "animo".to_string(),
        default_voice: state.registry.default_voice().to_string(),
        response_formats: vec!["wav".to_string()],
        voices: state.registry.voices(),
        max_input_chars: state.max_input_chars,
        max_sentence_chars: state.max_sentence_chars,
        runtime_degraded: false,
    })
}
