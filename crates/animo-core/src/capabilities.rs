use serde::Serialize;
use utoipa::ToSchema;

use crate::VoiceMetadata;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct CapabilitiesResponse {
    pub service: String,
    pub default_voice: String,
    pub response_formats: Vec<String>,
    pub voices: Vec<VoiceMetadata>,
    pub max_input_chars: usize,
    pub max_sentence_chars: usize,
    pub runtime_degraded: bool,
}
