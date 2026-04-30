use animo::config::Settings;

#[test]
fn default_settings_are_cpu_first_and_local() {
    let settings = Settings::default();

    assert_eq!(settings.server.port, 8080);
    assert_eq!(settings.inference.runtime_engine, "fake");
    assert_eq!(settings.inference.default_voice, "en");
    assert_eq!(settings.limits.max_speech_inferences, 1);
}

#[test]
fn settings_load_from_toml_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animo.toml");
    std::fs::write(
        &path,
        r#"
[server]
host = "127.0.0.1"
port = 9090
shutdown_grace_period_ms = 1000

[inference]
models_dir = "./var/models"
runtime_engine = "fake"
default_voice = "ru"
num_threads = 4

[limits]
max_speech_requests = 2
max_speech_inferences = 1
max_input_chars = 100
max_sentence_chars = 20
speech_inference_timeout_ms = 5000
runtime_degrade_after_consecutive_failures = 2
runtime_degraded_policy = "readiness_only"
runtime_degraded_recovery_cooldown_ms = 10000
"#,
    )
    .unwrap();

    let settings = Settings::from_path(path).unwrap();

    assert_eq!(settings.server.host, "127.0.0.1");
    assert_eq!(settings.server.port, 9090);
    assert_eq!(settings.inference.models_dir, "./var/models");
    assert_eq!(settings.inference.default_voice, "ru");
    assert_eq!(settings.limits.max_input_chars, 100);
}
