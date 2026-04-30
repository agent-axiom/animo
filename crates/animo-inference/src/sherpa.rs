use std::path::{Path, PathBuf};

use animo_core::VoiceMetadata;
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig,
    OfflineTtsModelConfig, OfflineTtsVitsModelConfig,
};

use crate::{EngineSynthesisOutput, EngineSynthesisRequest, InferenceError, TtsEngine};

pub enum SherpaBackend {
    Kokoro,
    Vits,
}

pub struct SherpaModelSpec {
    pub backend: SherpaBackend,
    pub model_dir: PathBuf,
    pub num_threads: i32,
}

pub struct SherpaTtsEngine {
    tts: OfflineTts,
}

impl SherpaTtsEngine {
    pub fn load(spec: SherpaModelSpec) -> Result<Self, InferenceError> {
        let config = match spec.backend {
            SherpaBackend::Kokoro => kokoro_config(&spec.model_dir, spec.num_threads),
            SherpaBackend::Vits => vits_config(&spec.model_dir, spec.num_threads),
        };
        let tts = OfflineTts::create(&config).ok_or_else(|| {
            InferenceError::Unavailable("failed to create sherpa OfflineTts".to_string())
        })?;
        Ok(Self { tts })
    }
}

impl TtsEngine for SherpaTtsEngine {
    fn synthesize(
        &self,
        request: EngineSynthesisRequest,
    ) -> Result<EngineSynthesisOutput, InferenceError> {
        let generation = GenerationConfig {
            sid: request.voice.speaker_id,
            speed: request.speed,
            ..Default::default()
        };
        let generated = self
            .tts
            .generate_with_config(&request.input, &generation, None::<fn(&[f32], f32) -> bool>)
            .ok_or_else(|| InferenceError::Runtime("sherpa generation failed".to_string()))?;
        let sample_rate_hz = u32::try_from(generated.sample_rate())
            .map_err(|_| InferenceError::Runtime("invalid sherpa sample rate".to_string()))?;
        let samples_i16 = generated
            .samples()
            .iter()
            .map(|sample| (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
            .collect::<Vec<_>>();
        let audio_duration_ms =
            ((samples_i16.len() as u128 * 1000) / sample_rate_hz as u128) as u64;

        Ok(EngineSynthesisOutput {
            samples_i16,
            sample_rate_hz,
            audio_duration_ms,
        })
    }
}

fn kokoro_config(model_dir: &Path, num_threads: i32) -> OfflineTtsConfig {
    OfflineTtsConfig {
        model: OfflineTtsModelConfig {
            kokoro: OfflineTtsKokoroModelConfig {
                model: Some(model_dir.join("model.int8.onnx").display().to_string()),
                voices: Some(model_dir.join("voices.bin").display().to_string()),
                tokens: Some(model_dir.join("tokens.txt").display().to_string()),
                data_dir: Some(model_dir.join("espeak-ng-data").display().to_string()),
                dict_dir: Some(model_dir.join("dict").display().to_string()),
                lexicon: Some(model_dir.join("lexicon-us-en.txt").display().to_string()),
                lang: Some("en-us".to_string()),
                ..Default::default()
            },
            num_threads,
            provider: Some("cpu".to_string()),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn vits_config(model_dir: &Path, num_threads: i32) -> OfflineTtsConfig {
    OfflineTtsConfig {
        model: OfflineTtsModelConfig {
            vits: OfflineTtsVitsModelConfig {
                model: Some(model_dir.join("model.onnx").display().to_string()),
                tokens: Some(model_dir.join("tokens.txt").display().to_string()),
                data_dir: Some(model_dir.join("espeak-ng-data").display().to_string()),
                length_scale: 1.0,
                noise_scale: 0.667,
                noise_scale_w: 0.8,
                ..Default::default()
            },
            num_threads,
            provider: Some("cpu".to_string()),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[allow(dead_code)]
fn _uses_voice_metadata(_: &VoiceMetadata) {}
