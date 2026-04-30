use animo::app::build_test_app;
use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn voices_endpoint_returns_three_mvp_voices() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/voices")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["voices"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn speech_endpoint_returns_wav_with_fake_engine() {
    let app = build_test_app();
    let request = Request::builder()
        .method(Method::POST)
        .uri("/v1/speech")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"input":"Hello","voice":"en","response_format":"wav"}"#,
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "audio/wav"
    );
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(body.starts_with(b"RIFF"));
}

#[tokio::test]
async fn bad_voice_returns_structured_error() {
    let app = build_test_app();
    let request = Request::builder()
        .method(Method::POST)
        .uri("/v1/speech")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"input":"Hello","voice":"de","response_format":"wav"}"#,
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["code"], "voice_not_found");
}

#[tokio::test]
async fn health_and_metrics_are_available() {
    let app = build_test_app();

    for path in ["/health/live", "/health/ready", "/metrics", "/openapi.json"] {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}
