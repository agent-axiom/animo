use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Clone, Error, Serialize, ToSchema, PartialEq, Eq)]
#[serde(tag = "code", content = "message", rename_all = "snake_case")]
pub enum AnimoError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("input is too large")]
    InputTooLarge,
    #[error("voice {0:?} is not configured")]
    VoiceNotFound(String),
    #[error("model does not match voice {0}")]
    ModelMismatch(String),
    #[error("language does not match voice {0}")]
    LanguageMismatch(String),
    #[error("unsupported response format: {0}")]
    UnsupportedFormat(String),
    #[error("service is overloaded")]
    Overloaded,
    #[error("engine unavailable: {0}")]
    EngineUnavailable(String),
    #[error("engine is degraded: {0}")]
    EngineDegraded(String),
    #[error("inference timed out")]
    InferenceTimeout,
    #[error("runtime error: {0}")]
    RuntimeError(String),
}

impl AnimoError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidRequest(_) => "invalid_request",
            Self::InputTooLarge => "input_too_large",
            Self::VoiceNotFound(_) => "voice_not_found",
            Self::ModelMismatch(_) => "model_mismatch",
            Self::LanguageMismatch(_) => "language_mismatch",
            Self::UnsupportedFormat(_) => "unsupported_format",
            Self::Overloaded => "overloaded",
            Self::EngineUnavailable(_) => "engine_unavailable",
            Self::EngineDegraded(_) => "engine_degraded",
            Self::InferenceTimeout => "inference_timeout",
            Self::RuntimeError(_) => "runtime_error",
        }
    }

    pub fn message(&self) -> String {
        self.to_string()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
}

impl From<&AnimoError> for ErrorResponse {
    fn from(error: &AnimoError) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.message(),
        }
    }
}
