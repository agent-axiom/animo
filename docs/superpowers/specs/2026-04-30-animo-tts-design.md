# Animo TTS Design

## Summary

`animo` is a CPU-first Rust TTS service and the planned TTS counterpart to
`aximo`. The MVP exposes HTTP synthesis, voice metadata, health/readiness,
OpenAPI docs, and Prometheus metrics. It starts with three offline voices:
Russian, English, and Chinese.

## Decisions

- Service name: `animo`.
- Runtime stack: Rust, `axum`, `tokio`, `sherpa_onnx::OfflineTts`.
- Workspace shape: `animo`, `animo-core`, `animo-inference`, `animo-audio`.
- MVP audio format: `audio/wav`.
- Compatibility alias: `POST /v1/audio/speech`.
- Models live outside git and are loaded from a configured model root.

## Initial Models

English and Chinese use the same Kokoro model artifact:

```text
kokoro-int8-multi-lang-v1_1
  backend: sherpa-kokoro
  en: speaker af_maple, sid 0
  zh: speaker zf_001, sid 3
```

Russian uses a Piper/VITS model:

```text
vits-piper-ru_RU-dmitri-medium
  backend: sherpa-vits-piper
  ru: speaker dmitri, sid 0
```

The implementation must keep license metadata per voice and expose it via
`/v1/voices` and `/v1/capabilities`.

## API

Planned endpoints:

```text
POST /v1/speech
POST /v1/audio/speech
GET  /v1/voices
GET  /v1/capabilities
GET  /health/live
GET  /health/ready
GET  /openapi.json
GET  /docs/
GET  /metrics
```

`POST /v1/speech` accepts `input`, `voice`, optional `model`, optional
`language`, `response_format`, and `speed`. MVP accepts only `wav`.

## Runtime

The service loads configured voices at startup. Shared model artifacts, such as
the Kokoro English/Chinese model, should be loaded once and addressed through
multiple voice records. Request admission, inference admission, and model
execution gates are separate. Blocking model calls run outside the async runtime.

Long text is normalized, split into bounded sentence chunks, synthesized in
order, concatenated as PCM, and encoded as WAV.

## Health And Metrics

Readiness fails if required configured voices cannot load or if repeated runtime
failures degrade a voice/model component. Metrics include request counts, error
codes, input length, synthesis latency, generated audio duration, RTF, wait time,
timeouts, active blocking tasks, and active model executions.

## Scope

MVP includes HTTP synthesis, static configured voices, WAV output, model metadata,
health/readiness, metrics, docs, Docker-ready config shape, and tests around the
service contracts.

MVP excludes voice cloning, SSML, GPU paths, compressed audio, WebSocket realtime,
dynamic model downloads during requests, and large-document streaming.
