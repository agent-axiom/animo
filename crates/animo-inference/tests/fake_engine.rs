use animo_core::{VoiceMetadata, VoiceRegistry};
use animo_inference::{EngineSynthesisRequest, FakeTtsEngine, TtsEngine};

#[test]
fn fake_engine_generates_deterministic_audio() {
    let registry = VoiceRegistry::default_mvp();
    let voice: VoiceMetadata = registry.resolve("en", Some("en"), Some("kokoro")).unwrap();
    let engine = FakeTtsEngine::new(24_000);

    let output = engine
        .synthesize(EngineSynthesisRequest {
            input: "hello".to_string(),
            voice,
            speed: 1.0,
        })
        .unwrap();

    assert_eq!(output.sample_rate_hz, 24_000);
    assert!(!output.samples_i16.is_empty());
    assert_eq!(output.audio_duration_ms, 250);
}
