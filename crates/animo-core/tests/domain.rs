use animo_core::{
    chunk_text, normalize_text, AnimoError, ResponseFormat, SpeechRequest, VoiceRegistry,
};

#[test]
fn wav_is_the_only_mvp_response_format() {
    assert_eq!(ResponseFormat::parse("wav").unwrap(), ResponseFormat::Wav);
    assert_eq!(
        ResponseFormat::parse("mp3").unwrap_err(),
        AnimoError::UnsupportedFormat("mp3".to_string())
    );
}

#[test]
fn voice_registry_rejects_language_mismatch() {
    let registry = VoiceRegistry::default_mvp();

    let error = registry
        .resolve("en", Some("ru"), Some("kokoro"))
        .unwrap_err();

    assert_eq!(error, AnimoError::LanguageMismatch("en".to_string()));
}

#[test]
fn text_normalization_and_chunking_are_stable() {
    let normalized = normalize_text("  Hello.\n\nWorld!  ");
    assert_eq!(normalized, "Hello. World!");

    let chunks = chunk_text("Hello. World! 你好。", 100, 40).unwrap();
    assert_eq!(chunks, vec!["Hello.", "World!", "你好。"]);
}

#[test]
fn empty_input_is_invalid() {
    let request = SpeechRequest {
        input: "   ".to_string(),
        voice: Some("en".to_string()),
        model: None,
        language: None,
        response_format: None,
        speed: None,
    };

    assert_eq!(
        request.normalized_input().unwrap_err(),
        AnimoError::InvalidRequest("input is empty".to_string())
    );
}
