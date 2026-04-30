use std::{env, fs, path::Path, str::FromStr};

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub server: ServerSettings,
    pub limits: LimitSettings,
    pub inference: InferenceSettings,
}

impl Settings {
    pub fn load() -> anyhow::Result<Self> {
        let mut settings = match env::var("ANIMO_CONFIG") {
            Ok(path) => Self::from_path(path),
            Err(_) => Ok(Self::default()),
        }?;
        settings.apply_env_overrides()?;
        Ok(settings)
    }

    pub fn from_path(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path)?;
        Ok(toml::from_str(&contents)?)
    }

    fn apply_env_overrides(&mut self) -> anyhow::Result<()> {
        if let Some(value) = env_string("ANIMO_SERVER_HOST")? {
            self.server.host = value;
        }
        if let Some(value) = env_parse("ANIMO_SERVER_PORT")? {
            self.server.port = value;
        }
        if let Some(value) = env_parse("ANIMO_SHUTDOWN_GRACE_PERIOD_MS")? {
            self.server.shutdown_grace_period_ms = value;
        }
        if let Some(value) = env_string("ANIMO_MODELS_DIR")? {
            self.inference.models_dir = value;
        }
        if let Some(value) = env_string("ANIMO_RUNTIME_ENGINE")? {
            self.inference.runtime_engine = value;
        }
        if let Some(value) = env_string("ANIMO_DEFAULT_VOICE")? {
            self.inference.default_voice = value;
        }
        if let Some(value) = env_parse("ANIMO_MAX_SPEECH_REQUESTS")? {
            self.limits.max_speech_requests = value;
        }
        if let Some(value) = env_parse("ANIMO_MAX_SPEECH_INFERENCES")? {
            self.limits.max_speech_inferences = value;
        }
        if let Some(value) = env_parse("ANIMO_MAX_INPUT_CHARS")? {
            self.limits.max_input_chars = value;
        }
        if let Some(value) = env_parse("ANIMO_MAX_SENTENCE_CHARS")? {
            self.limits.max_sentence_chars = value;
        }
        if let Some(value) = env_parse("ANIMO_SPEECH_INFERENCE_TIMEOUT_MS")? {
            self.limits.speech_inference_timeout_ms = value;
        }
        Ok(())
    }
}

fn env_string(name: &str) -> anyhow::Result<Option<String>> {
    match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error).with_context(|| format!("invalid {name}")),
    }
}

fn env_parse<T>(name: &str) -> anyhow::Result<Option<T>>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    let Some(value) = env_string(name)? else {
        return Ok(None);
    };
    value
        .parse::<T>()
        .map(Some)
        .map_err(|error| anyhow::anyhow!("invalid {name} value {value:?}: {error}"))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
    pub shutdown_grace_period_ms: u64,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            shutdown_grace_period_ms: 30_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LimitSettings {
    pub max_speech_requests: usize,
    pub max_speech_inferences: usize,
    pub max_input_chars: usize,
    pub max_sentence_chars: usize,
    pub speech_inference_timeout_ms: u64,
    pub runtime_degrade_after_consecutive_failures: u64,
    pub runtime_degraded_policy: String,
    pub runtime_degraded_recovery_cooldown_ms: u64,
}

impl Default for LimitSettings {
    fn default() -> Self {
        Self {
            max_speech_requests: 8,
            max_speech_inferences: 1,
            max_input_chars: 4_000,
            max_sentence_chars: 500,
            speech_inference_timeout_ms: 120_000,
            runtime_degrade_after_consecutive_failures: 3,
            runtime_degraded_policy: "readiness_only".to_string(),
            runtime_degraded_recovery_cooldown_ms: 30_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct InferenceSettings {
    pub models_dir: String,
    pub runtime_engine: String,
    pub default_voice: String,
    pub num_threads: i32,
}

impl Default for InferenceSettings {
    fn default() -> Self {
        Self {
            models_dir: "/var/lib/animo/models".to_string(),
            runtime_engine: "fake".to_string(),
            default_voice: "en".to_string(),
            num_threads: 2,
        }
    }
}
