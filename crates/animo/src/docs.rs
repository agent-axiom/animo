use animo_core::{
    CapabilitiesResponse, ErrorResponse, SpeechRequest, VoiceMetadata, VoicesResponse,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::http::speech::speech,
        crate::http::voices::voices,
        crate::http::capabilities::capabilities
    ),
    components(schemas(
        SpeechRequest,
        VoiceMetadata,
        VoicesResponse,
        CapabilitiesResponse,
        ErrorResponse
    )),
    tags((name = "animo", description = "CPU-first local TTS service"))
)]
struct ApiDoc;

pub fn router() -> axum::Router<crate::app::AppState> {
    SwaggerUi::new("/docs")
        .url("/openapi.json", ApiDoc::openapi())
        .into()
}
