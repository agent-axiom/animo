use std::f32::consts::TAU;

use animo_core::VoiceMetadata;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct EngineSynthesisRequest {
    pub input: String,
    pub voice: VoiceMetadata,
    pub speed: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineSynthesisOutput {
    pub samples_i16: Vec<i16>,
    pub sample_rate_hz: u32,
    pub audio_duration_ms: u64,
}

pub trait TtsEngine: Send + Sync {
    fn synthesize(
        &self,
        request: EngineSynthesisRequest,
    ) -> Result<EngineSynthesisOutput, InferenceError>;
}

#[derive(Debug, Error)]
pub enum InferenceError {
    #[error("engine unavailable: {0}")]
    Unavailable(String),
    #[error("runtime inference error: {0}")]
    Runtime(String),
}

#[derive(Debug, Clone)]
pub struct FakeTtsEngine {
    sample_rate_hz: u32,
}

impl FakeTtsEngine {
    pub const fn new(sample_rate_hz: u32) -> Self {
        Self { sample_rate_hz }
    }
}

impl TtsEngine for FakeTtsEngine {
    fn synthesize(
        &self,
        request: EngineSynthesisRequest,
    ) -> Result<EngineSynthesisOutput, InferenceError> {
        let sample_rate = self.sample_rate_hz.max(1);
        let duration_ms = 250_u64.max((request.input.chars().count() as u64).saturating_mul(20));
        let sample_count = (sample_rate as u64 * duration_ms / 1000) as usize;
        let frequency = match request.voice.language.as_str() {
            "ru" => 330.0,
            "zh" => 550.0,
            _ => 440.0,
        };
        let amplitude = i16::MAX as f32 * 0.1;
        let samples_i16 = (0..sample_count)
            .map(|index| {
                let phase = (index as f32 * frequency * TAU) / sample_rate as f32;
                (phase.sin() * amplitude) as i16
            })
            .collect();

        Ok(EngineSynthesisOutput {
            samples_i16,
            sample_rate_hz: sample_rate,
            audio_duration_ms: duration_ms,
        })
    }
}

pub struct UnavailableTtsEngine {
    reason: String,
}

impl UnavailableTtsEngine {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl TtsEngine for UnavailableTtsEngine {
    fn synthesize(
        &self,
        _request: EngineSynthesisRequest,
    ) -> Result<EngineSynthesisOutput, InferenceError> {
        Err(InferenceError::Unavailable(self.reason.clone()))
    }
}
