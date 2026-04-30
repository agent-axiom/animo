use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{normalize_text, AnimoError};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseFormat {
    Wav,
}

impl ResponseFormat {
    pub fn parse(value: &str) -> Result<Self, AnimoError> {
        match value {
            "wav" => Ok(Self::Wav),
            other => Err(AnimoError::UnsupportedFormat(other.to_string())),
        }
    }

    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Wav => "audio/wav",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct SpeechRequest {
    pub input: String,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub response_format: Option<String>,
    #[serde(default)]
    pub speed: Option<f32>,
}

impl SpeechRequest {
    pub fn normalized_input(&self) -> Result<String, AnimoError> {
        let normalized = normalize_text(&self.input);
        if normalized.is_empty() {
            return Err(AnimoError::InvalidRequest("input is empty".to_string()));
        }
        Ok(normalized)
    }

    pub fn response_format(&self) -> Result<ResponseFormat, AnimoError> {
        self.response_format
            .as_deref()
            .map(ResponseFormat::parse)
            .unwrap_or(Ok(ResponseFormat::Wav))
    }

    pub fn speed(&self) -> f32 {
        self.speed.unwrap_or(1.0).clamp(0.5, 2.0)
    }
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct SpeechMetadata {
    pub voice: String,
    pub model: String,
    pub language: String,
    pub audio_duration_ms: u64,
    pub processing_ms: u64,
}
