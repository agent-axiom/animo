use std::time::Instant;

use animo_audio::encode_wav_i16;
use animo_core::{chunk_text, AnimoError, ErrorResponse, ResponseFormat, SpeechRequest};
use animo_inference::{EngineSynthesisOutput, EngineSynthesisRequest, InferenceError};
use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use crate::app::AppState;

#[utoipa::path(
    post,
    path = "/v1/speech",
    request_body = SpeechRequest,
    responses(
        (status = 200, description = "Generated WAV audio", content_type = "audio/wav"),
        (status = 400, description = "Invalid synthesis request", body = ErrorResponse),
        (status = 404, description = "Voice not found", body = ErrorResponse),
        (status = 429, description = "Service overloaded", body = ErrorResponse),
        (status = 503, description = "Engine unavailable", body = ErrorResponse)
    )
)]
pub async fn speech(State(state): State<AppState>, Json(request): Json<SpeechRequest>) -> Response {
    match speech_inner(state.clone(), request).await {
        Ok(response) => response,
        Err(error) => {
            let status = status_for_error(&error);
            state.metrics.record_error(error.code());
            state
                .metrics
                .record_http_response(status.as_u16(), error.code());
            api_error_from(error)
        }
    }
}

async fn speech_inner(state: AppState, request: SpeechRequest) -> Result<Response, AnimoError> {
    let started = Instant::now();
    let _request_permit = state.scheduler.try_acquire_speech_request()?;
    let format = request.response_format()?;
    let input = request.normalized_input()?;
    let voice_id = request
        .voice
        .as_deref()
        .unwrap_or_else(|| state.registry.default_voice());
    let voice = state.registry.resolve(
        voice_id,
        request.language.as_deref(),
        request.model.as_deref(),
    )?;
    let chunks = chunk_text(&input, state.max_input_chars, state.max_sentence_chars)?;
    let runtime = state
        .engines
        .get(&voice.model)
        .cloned()
        .ok_or_else(|| AnimoError::EngineUnavailable(voice.model.clone()))?;
    let _inference_permit = state.scheduler.try_acquire_speech_inference()?;

    let mut samples = Vec::new();
    let mut sample_rate_hz = voice.sample_rate_hz;
    let mut audio_duration_ms = 0_u64;
    for chunk in chunks {
        let output = run_inference_chunk(&state, &runtime, &voice, chunk, request.speed()).await?;
        sample_rate_hz = output.sample_rate_hz;
        audio_duration_ms = audio_duration_ms.saturating_add(output.audio_duration_ms);
        samples.extend(output.samples_i16);
    }

    let wav = match format {
        ResponseFormat::Wav => encode_wav_i16(&samples, sample_rate_hz)
            .map_err(|error| AnimoError::RuntimeError(error.to_string()))?,
    };
    state.metrics.record_speech_success(
        &voice.id,
        "wav",
        input.chars().count(),
        started.elapsed(),
        audio_duration_ms,
    );
    state
        .metrics
        .record_http_response(StatusCode::OK.as_u16(), "ok");

    Ok(([(header::CONTENT_TYPE, format.media_type())], wav).into_response())
}

async fn run_inference_chunk(
    state: &AppState,
    runtime: &crate::engine_runtime::EngineRuntime,
    voice: &animo_core::VoiceMetadata,
    input: String,
    speed: f32,
) -> Result<EngineSynthesisOutput, AnimoError> {
    let engine = runtime.engine();
    let execution_permit = runtime.acquire_execution().await;
    let voice_for_request = voice.clone();
    let model = voice.model.clone();
    state.metrics.inc_blocking_tasks_active();
    state.metrics.inc_model_executions_active(model.clone());
    let handle = tokio::task::spawn_blocking(move || {
        let _execution_permit = execution_permit;
        engine.synthesize(EngineSynthesisRequest {
            input,
            voice: voice_for_request,
            speed,
        })
    });

    let result = match tokio::time::timeout(state.speech_inference_timeout, handle).await {
        Ok(joined) => joined
            .map_err(|error| AnimoError::RuntimeError(error.to_string()))
            .and_then(|inner| inner.map_err(map_inference_error)),
        Err(_) => {
            state.metrics.record_inference_timeout(&voice.id);
            Err(AnimoError::InferenceTimeout)
        }
    };
    state.metrics.dec_blocking_tasks_active();
    state.metrics.dec_model_executions_active(model);
    result
}

fn map_inference_error(error: InferenceError) -> AnimoError {
    match error {
        InferenceError::Unavailable(reason) => AnimoError::EngineUnavailable(reason),
        InferenceError::Runtime(reason) => AnimoError::RuntimeError(reason),
    }
}

fn api_error_from(error: AnimoError) -> Response {
    let status = status_for_error(&error);
    (status, Json(ErrorResponse::from(&error))).into_response()
}

fn status_for_error(error: &AnimoError) -> StatusCode {
    match error {
        AnimoError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
        AnimoError::InputTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        AnimoError::VoiceNotFound(_) => StatusCode::NOT_FOUND,
        AnimoError::ModelMismatch(_) | AnimoError::LanguageMismatch(_) => StatusCode::BAD_REQUEST,
        AnimoError::UnsupportedFormat(_) => StatusCode::BAD_REQUEST,
        AnimoError::Overloaded => StatusCode::TOO_MANY_REQUESTS,
        AnimoError::EngineUnavailable(_) | AnimoError::EngineDegraded(_) => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        AnimoError::InferenceTimeout => StatusCode::GATEWAY_TIMEOUT,
        AnimoError::RuntimeError(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
