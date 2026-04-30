use std::{collections::BTreeMap, sync::Arc};

use animo_core::VoiceRegistry;
use animo_inference::{FakeTtsEngine, TtsEngine};

use crate::{app::build_app, config::Settings};

pub async fn run_service() -> anyhow::Result<()> {
    let settings = Settings::load()?;
    let engines = load_engines(&settings)?;
    let bind_address = format!("{}:{}", settings.server.host, settings.server.port);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;
    let app = build_app(settings, engines);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

pub fn load_engines(settings: &Settings) -> anyhow::Result<BTreeMap<String, Arc<dyn TtsEngine>>> {
    if settings.inference.runtime_engine == "fake" {
        return Ok(fake_engines());
    }

    #[cfg(feature = "real-tts")]
    {
        return load_sherpa_engines(settings);
    }

    #[cfg(not(feature = "real-tts"))]
    {
        anyhow::bail!(
            "runtime_engine={} requires building with --features real-tts",
            settings.inference.runtime_engine
        );
    }
}

fn fake_engines() -> BTreeMap<String, Arc<dyn TtsEngine>> {
    let mut engines = BTreeMap::new();
    let registry = VoiceRegistry::default_mvp();
    for voice in registry.voices() {
        engines.entry(voice.model.clone()).or_insert_with(|| {
            Arc::new(FakeTtsEngine::new(voice.sample_rate_hz)) as Arc<dyn TtsEngine>
        });
    }
    engines
}

#[cfg(feature = "real-tts")]
fn load_sherpa_engines(
    settings: &Settings,
) -> anyhow::Result<BTreeMap<String, Arc<dyn TtsEngine>>> {
    use std::path::Path;

    use animo_inference::sherpa::{SherpaBackend, SherpaModelSpec, SherpaTtsEngine};

    let mut engines = BTreeMap::new();
    let models_dir = Path::new(&settings.inference.models_dir);
    engines.insert(
        "kokoro-int8-multi-lang-v1_1".to_string(),
        Arc::new(SherpaTtsEngine::load(SherpaModelSpec {
            backend: SherpaBackend::Kokoro,
            model_dir: models_dir.join("kokoro-int8-multi-lang-v1_1"),
            num_threads: settings.inference.num_threads,
        })?) as Arc<dyn TtsEngine>,
    );
    engines.insert(
        "vits-piper-ru_RU-dmitri-medium".to_string(),
        Arc::new(SherpaTtsEngine::load(SherpaModelSpec {
            backend: SherpaBackend::Vits,
            model_dir: models_dir.join("vits-piper-ru_RU-dmitri-medium"),
            num_threads: settings.inference.num_threads,
        })?) as Arc<dyn TtsEngine>,
    );
    Ok(engines)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl-C handler");
    };

    #[cfg(unix)]
    {
        let terminate = async {
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("install SIGTERM handler")
                .recv()
                .await;
        };
        tokio::select! {
            _ = ctrl_c => {}
            _ = terminate => {}
        }
    }

    #[cfg(not(unix))]
    ctrl_c.await;
}
