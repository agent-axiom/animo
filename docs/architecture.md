# Animo Architecture

`animo` is a CPU-first TTS microservice for local text-to-speech models. The
service shape intentionally mirrors `aximo`: a Rust HTTP service with explicit
runtime boundaries, model capability metadata, readiness degradation, OpenAPI
docs, and Prometheus metrics.

## Goals

- Serve local TTS over HTTP with no paid API dependency.
- Start with three voices: Russian, English, and Chinese.
- Keep the first runtime CPU-only.
- Keep model artifacts out of git.
- Make model/license metadata visible to API clients.
- Preserve clean backend boundaries so Kokoro, Piper/VITS, and later engines can
  coexist.

## Non-Goals For MVP

- Voice cloning.
- SSML.
- WebSocket realtime synthesis.
- GPU-specific runtime paths.
- Dynamic model download inside a synthesis request.
- Audiobook-scale streaming.
- MP3/OGG encoding in the first implementation.

## Components

```mermaid
flowchart LR
    Client["HTTP client"] --> API["crates/animo"]
    API --> Core["crates/animo-core"]
    API --> Inference["crates/animo-inference"]
    API --> Audio["crates/animo-audio"]
    API --> Voices["/v1/voices"]
    API --> Capabilities["/v1/capabilities"]
    API --> Metrics["/metrics"]
    Inference --> Sherpa["sherpa_onnx OfflineTts"]
    Sherpa --> Models["Local model directory"]
```

## Workspace Boundaries

`crates/animo` owns the HTTP surface, application state, config loading, runtime
health, docs, and metrics. It should not contain model-specific inference logic.

`crates/animo-core` owns request/response domain types, voice metadata, voice
registry behavior, scheduler permits, text limits, and sentence chunking. It
should be testable without loading real models.

`crates/animo-inference` owns the `TtsEngine` trait and concrete adapters. The
MVP adapter is backed by `sherpa_onnx::OfflineTts`. This crate translates between
animo domain requests and model-specific config such as Kokoro speaker IDs or
VITS token/data paths.

`crates/animo-audio` owns generated audio helpers: PCM sample conversion, WAV
encoding, duration measurement, and later optional compressed encoders.

## Request Flow

```mermaid
sequenceDiagram
    participant C as Client
    participant A as animo HTTP
    participant V as Voice Registry
    participant S as Scheduler
    participant N as Text Chunker
    participant G as Model Gate
    participant E as TTS Engine
    participant W as WAV Encoder

    C->>A: POST /v1/speech
    A->>V: resolve voice/model/language
    V-->>A: voice metadata + engine handle
    A->>S: acquire request permit
    S-->>A: request permit
    A->>N: validate and split text
    N-->>A: bounded sentence chunks
    A->>S: acquire inference permit
    S-->>A: inference permit
    A->>G: wait for model execution slot
    G-->>A: model execution permit
    A->>E: synthesize chunks
    E-->>A: PCM samples + sample rate
    A->>W: encode WAV
    W-->>A: audio/wav bytes
    A-->>C: audio/wav
```

## API Contracts

### `POST /v1/speech`

Primary synthesis endpoint.

```json
{
  "input": "Hello from local text to speech.",
  "voice": "en",
  "model": "kokoro",
  "language": "en",
  "response_format": "wav",
  "speed": 1.0
}
```

MVP behavior:

- `input` is required and bounded by configured character limits.
- `voice` is required unless a default voice is configured.
- `language` is optional but must match the selected voice if provided.
- `model` is optional and must match the selected voice if provided.
- `response_format` defaults to `wav`; only `wav` is accepted in MVP.
- `speed` defaults to `1.0` and is clamped to a configured range.
- Successful responses return `audio/wav`.

### `POST /v1/audio/speech`

Compatibility alias for clients expecting an OpenAI-style speech path. It uses
the same handler and request model as `/v1/speech`.

### `GET /v1/voices`

Returns configured voices and their metadata:

```json
{
  "voices": [
    {
      "id": "en",
      "display_name": "English",
      "language": "en",
      "backend": "sherpa-kokoro",
      "model": "kokoro-int8-multi-lang-v1_1",
      "speaker_id": 0,
      "speaker_name": "af_maple",
      "sample_rate_hz": 24000,
      "license": "Apache-2.0",
      "supports_speed": true,
      "supports_streaming": false
    }
  ]
}
```

### `GET /v1/capabilities`

Reports the active runtime contract: supported formats, voices, languages,
backend kinds, model sample rates, max input limits, streaming support, and
whether the runtime is degraded.

## Initial Model Set

The initial model set uses two local model families for three voices:

```text
model.kokoro_zh_en
  backend: sherpa-kokoro
  artifact: kokoro-int8-multi-lang-v1_1
  voices:
    en: sid 0, speaker af_maple
    zh: sid 3, speaker zf_001

model.piper_ru
  backend: sherpa-vits-piper
  artifact: vits-piper-ru_RU-dmitri-medium
  voices:
    ru: sid 0, speaker dmitri
```

Kokoro is the preferred quality path for English and Chinese because it is
modern, compact, and available through sherpa-onnx Kokoro support. Piper/VITS is
the pragmatic Russian path because Russian Kokoro-quality CPU/ONNX options with
clean Rust integration are not yet as mature.

## Runtime Model Convention

Models live outside git and are loaded from `Settings.inference.models_dir`.
The default local layout should be:

```text
var/models/
  kokoro-int8-multi-lang-v1_1/
  vits-piper-ru_RU-dmitri-medium/
```

The config owns voice-to-model mapping:

```toml
[inference]
models_dir = "/var/lib/animo/models"

[voices.en]
language = "en"
backend = "sherpa-kokoro"
model_path = "kokoro-int8-multi-lang-v1_1"
speaker_id = 0
speaker_name = "af_maple"

[voices.zh]
language = "zh"
backend = "sherpa-kokoro"
model_path = "kokoro-int8-multi-lang-v1_1"
speaker_id = 3
speaker_name = "zf_001"

[voices.ru]
language = "ru"
backend = "sherpa-vits-piper"
model_path = "vits-piper-ru_RU-dmitri-medium"
speaker_id = 0
speaker_name = "dmitri"
```

If two voices share the same backend and model path, `animo` should load one
engine instance and expose separate voice records with different speaker IDs.
The shared engine has one model execution gate by default.

## Scheduling And Backpressure

The scheduler should keep request admission separate from model execution:

- `max_speech_requests` bounds accepted HTTP synthesis work.
- `max_speech_inferences` bounds queued inference work.
- Per-model execution gates protect loaded model instances.
- `speech_inference_timeout_ms` bounds client wait time.

Timeouts do not imply that a blocking backend call was killed. The model gate
stays held until the backend call exits.

## Text Processing

MVP text processing should be conservative:

- Enforce `max_input_chars`.
- Normalize newlines and repeated whitespace.
- Split long text by paragraphs and sentence punctuation.
- Enforce `max_sentence_chars` after chunking.
- Preserve input text order when concatenating generated PCM chunks.

Language-specific normalization, number expansion, and SSML can be added later.

## Audio Output

MVP returns `audio/wav` with PCM samples generated by the selected backend. WAV
encoding should live in `crates/animo-audio`. Optional `ogg` and `mp3` support
can be added through explicit encoder modules later.

Generated audio duration is measured from sample count and sample rate. TTS RTF
is measured as:

```text
synthesis_wall_seconds / generated_audio_seconds
```

## Health

`GET /health/live` is process liveness.

`GET /health/ready` reflects model and runtime health. The service should return
`503` if any configured voice required for the current deployment fails to load
or crosses the degradation threshold after repeated inference failures.

Runtime health is tracked per component key:

```text
voice:en
voice:zh
voice:ru
model:kokoro-int8-multi-lang-v1_1
model:vits-piper-ru_RU-dmitri-medium
```

The degraded policy should support:

- `readiness_only`: readiness fails, direct requests may still retry.
- `fail_fast_inference`: degraded voices reject new requests except recovery
  probes after cooldown.

## Metrics

Prometheus metrics should use low-cardinality labels from configured voices and
models:

```text
animo_http_requests_total{status,code}
animo_errors_total{code}
animo_speech_requests_total{voice,format,status}
animo_input_chars_bucket{voice}
animo_synthesis_seconds_bucket{voice}
animo_audio_duration_seconds_bucket{voice}
animo_rtf_bucket{voice}
animo_inference_wait_seconds_bucket{voice}
animo_model_execution_wait_seconds_bucket{model}
animo_inference_timeouts_total{voice}
animo_blocking_tasks_active
animo_model_executions_active{model}
animo_runtime_component_healthy{component}
```

## Error Model

Errors before the audio body starts are structured JSON:

```json
{
  "code": "voice_not_found",
  "message": "voice 'de' is not configured"
}
```

Initial error codes:

- `invalid_request`
- `input_too_large`
- `voice_not_found`
- `model_mismatch`
- `language_mismatch`
- `unsupported_format`
- `overloaded`
- `engine_unavailable`
- `engine_degraded`
- `inference_timeout`
- `runtime_error`

## Configuration

`ANIMO_CONFIG` points to a TOML config file. Environment variables should overlay
the TOML after loading:

```text
ANIMO_SERVER_HOST
ANIMO_SERVER_PORT
ANIMO_SHUTDOWN_GRACE_PERIOD_MS
ANIMO_MODELS_DIR
ANIMO_DEFAULT_VOICE
ANIMO_MAX_SPEECH_REQUESTS
ANIMO_MAX_SPEECH_INFERENCES
ANIMO_MAX_INPUT_CHARS
ANIMO_MAX_SENTENCE_CHARS
ANIMO_SPEECH_INFERENCE_TIMEOUT_MS
ANIMO_RUNTIME_DEGRADE_AFTER_CONSECUTIVE_FAILURES
ANIMO_RUNTIME_DEGRADED_POLICY
ANIMO_RUNTIME_DEGRADED_RECOVERY_COOLDOWN_MS
```

## Future Extensions

- Sentence-level streaming over HTTP chunked transfer.
- WebSocket text-to-audio streaming.
- Kokoro voice selection beyond the three default voices.
- Higher-quality English defaults after local benchmark comparison.
- Additional Russian backend if a modern permissive CPU/ONNX model becomes
  available.
- Compressed audio formats.
- Optional response caching by normalized text, voice, speed, and format hash.
