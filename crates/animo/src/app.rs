use std::{collections::BTreeMap, sync::Arc, time::Duration};

use animo_core::{Scheduler, VoiceRegistry};
use animo_inference::{FakeTtsEngine, TtsEngine};
use axum::{extract::DefaultBodyLimit, Router};

use crate::{config::Settings, engine_runtime::EngineRuntime, http, metrics::Metrics};

#[derive(Clone)]
pub struct AppState {
    pub registry: VoiceRegistry,
    pub engines: Arc<BTreeMap<String, EngineRuntime>>,
    pub scheduler: Scheduler,
    pub max_input_chars: usize,
    pub max_sentence_chars: usize,
    pub speech_inference_timeout: Duration,
    pub metrics: Metrics,
}

pub fn build_app(settings: Settings, engines: BTreeMap<String, Arc<dyn TtsEngine>>) -> Router {
    let registry = VoiceRegistry::default_mvp();
    let engine_runtimes = engines
        .into_iter()
        .map(|(model, engine)| (model, EngineRuntime::new(engine)))
        .collect::<BTreeMap<_, _>>();
    let state = AppState {
        registry,
        engines: Arc::new(engine_runtimes),
        scheduler: Scheduler::new(
            settings.limits.max_speech_requests,
            settings.limits.max_speech_inferences,
        ),
        max_input_chars: settings.limits.max_input_chars,
        max_sentence_chars: settings.limits.max_sentence_chars,
        speech_inference_timeout: Duration::from_millis(
            settings.limits.speech_inference_timeout_ms,
        ),
        metrics: Metrics::default(),
    };

    Router::new()
        .route("/health/live", axum::routing::get(http::health::live))
        .route("/health/ready", axum::routing::get(http::health::ready))
        .route("/v1/voices", axum::routing::get(http::voices::voices))
        .route(
            "/v1/capabilities",
            axum::routing::get(http::capabilities::capabilities),
        )
        .route("/v1/speech", axum::routing::post(http::speech::speech))
        .route(
            "/v1/audio/speech",
            axum::routing::post(http::speech::speech),
        )
        .route("/metrics", axum::routing::get(crate::metrics::metrics))
        .merge(crate::docs::router())
        .layer(DefaultBodyLimit::max(1_000_000))
        .with_state(state)
}

pub fn build_test_app() -> Router {
    let engine = Arc::new(FakeTtsEngine::new(24_000)) as Arc<dyn TtsEngine>;
    let mut engines = BTreeMap::new();
    engines.insert(
        "kokoro-int8-multi-lang-v1_1".to_string(),
        Arc::clone(&engine),
    );
    engines.insert("vits-piper-ru_RU-dmitri-medium".to_string(), engine);
    build_app(Settings::default(), engines)
}
