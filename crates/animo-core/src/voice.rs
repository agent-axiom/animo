use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AnimoError;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct VoiceMetadata {
    pub id: String,
    pub display_name: String,
    pub language: String,
    pub backend: String,
    pub model: String,
    pub speaker_id: i32,
    pub speaker_name: String,
    pub sample_rate_hz: u32,
    pub license: String,
    pub source_url: String,
    pub supports_speed: bool,
    pub supports_streaming: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct VoicesResponse {
    pub voices: Vec<VoiceMetadata>,
}

#[derive(Debug, Clone)]
pub struct VoiceRegistry {
    default_voice: String,
    voices: BTreeMap<String, VoiceMetadata>,
}

impl VoiceRegistry {
    pub fn new(
        default_voice: impl Into<String>,
        voices: Vec<VoiceMetadata>,
    ) -> Result<Self, AnimoError> {
        let default_voice = default_voice.into();
        let mut map = BTreeMap::new();
        for voice in voices {
            if voice.license.trim().is_empty() || voice.source_url.trim().is_empty() {
                return Err(AnimoError::InvalidRequest(format!(
                    "voice {} is missing license metadata",
                    voice.id
                )));
            }
            map.insert(voice.id.clone(), voice);
        }
        if !map.contains_key(&default_voice) {
            return Err(AnimoError::VoiceNotFound(default_voice));
        }
        Ok(Self {
            default_voice,
            voices: map,
        })
    }

    pub fn default_mvp() -> Self {
        Self::new(
            "en",
            vec![
                VoiceMetadata {
                    id: "en".to_string(),
                    display_name: "English".to_string(),
                    language: "en".to_string(),
                    backend: "sherpa-kokoro".to_string(),
                    model: "kokoro-int8-multi-lang-v1_1".to_string(),
                    speaker_id: 0,
                    speaker_name: "af_maple".to_string(),
                    sample_rate_hz: 24_000,
                    license: "Apache-2.0".to_string(),
                    source_url: "https://huggingface.co/hexgrad/Kokoro-82M".to_string(),
                    supports_speed: true,
                    supports_streaming: false,
                },
                VoiceMetadata {
                    id: "ru".to_string(),
                    display_name: "Russian".to_string(),
                    language: "ru".to_string(),
                    backend: "sherpa-vits-piper".to_string(),
                    model: "vits-piper-ru_RU-dmitri-medium".to_string(),
                    speaker_id: 0,
                    speaker_name: "dmitri".to_string(),
                    sample_rate_hz: 22_050,
                    license: "see-model-card".to_string(),
                    source_url: "https://huggingface.co/rhasspy/piper-voices/blob/main/ru/ru_RU/dmitri/medium/MODEL_CARD".to_string(),
                    supports_speed: true,
                    supports_streaming: false,
                },
                VoiceMetadata {
                    id: "zh".to_string(),
                    display_name: "Chinese".to_string(),
                    language: "zh".to_string(),
                    backend: "sherpa-kokoro".to_string(),
                    model: "kokoro-int8-multi-lang-v1_1".to_string(),
                    speaker_id: 3,
                    speaker_name: "zf_001".to_string(),
                    sample_rate_hz: 24_000,
                    license: "Apache-2.0".to_string(),
                    source_url: "https://huggingface.co/hexgrad/Kokoro-82M".to_string(),
                    supports_speed: true,
                    supports_streaming: false,
                },
            ],
        )
        .expect("default MVP voices are valid")
    }

    pub fn default_voice(&self) -> &str {
        &self.default_voice
    }

    pub fn voices(&self) -> Vec<VoiceMetadata> {
        self.voices.values().cloned().collect()
    }

    pub fn resolve(
        &self,
        voice: &str,
        language: Option<&str>,
        model: Option<&str>,
    ) -> Result<VoiceMetadata, AnimoError> {
        let metadata = self
            .voices
            .get(voice)
            .cloned()
            .ok_or_else(|| AnimoError::VoiceNotFound(voice.to_string()))?;
        if let Some(language) = language {
            if language != metadata.language {
                return Err(AnimoError::LanguageMismatch(metadata.id));
            }
        }
        if let Some(model) = model {
            let backend_alias = metadata
                .backend
                .strip_prefix("sherpa-")
                .unwrap_or(&metadata.backend);
            if model != metadata.model && model != metadata.backend && model != backend_alias {
                return Err(AnimoError::ModelMismatch(metadata.id));
            }
        }
        Ok(metadata)
    }
}

impl Default for VoiceRegistry {
    fn default() -> Self {
        Self::default_mvp()
    }
}
