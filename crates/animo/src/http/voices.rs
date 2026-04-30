use animo_core::VoicesResponse;
use axum::{extract::State, Json};

use crate::app::AppState;

#[utoipa::path(
    get,
    path = "/v1/voices",
    responses((status = 200, description = "Configured voices", body = VoicesResponse))
)]
pub async fn voices(State(state): State<AppState>) -> Json<VoicesResponse> {
    Json(VoicesResponse {
        voices: state.registry.voices(),
    })
}
