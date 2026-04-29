# Model Licenses

`animo` does not commit model artifacts to git. This file tracks the intended
runtime artifacts and the license/provenance notes that must be exposed through
`GET /v1/voices` and `GET /v1/capabilities`.

This is not legal advice. Before publishing a container image, hosted demo, or
commercial distribution, re-check the upstream model cards and preserve their
license files with the downloaded artifacts.

## MVP Model Set

| Voice | Runtime artifact | Source | License note | Status |
| --- | --- | --- | --- | --- |
| `en` | `kokoro-int8-multi-lang-v1_1` | [sherpa-onnx Kokoro docs](https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html), [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M), [Kokoro v1.1 sample page](https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html) | Kokoro model card lists Apache-2.0. The sherpa package is a converted ONNX runtime artifact. | Approved for MVP candidate |
| `zh` | `kokoro-int8-multi-lang-v1_1` | Same as `en` | Same shared model artifact, Chinese speaker ID. | Approved for MVP candidate |
| `ru` | `vits-piper-ru_RU-dmitri-medium` | [Piper voices](https://tderflinger.github.io/piper-docs/about/voices/), [dmitri model card](https://huggingface.co/rhasspy/piper-voices/blob/main/ru/ru_RU/dmitri/medium/MODEL_CARD) | Piper voice repo metadata is MIT; the dmitri model card lists a CC0 dataset and notes finetuning from U.S. English lessac medium. Keep the upstream model card with the artifact and re-check before redistribution. | Approved for MVP candidate with license metadata |

## Excluded From MVP

| Model family | Reason |
| --- | --- |
| `ru_RU-ruslan-medium` Piper voice | Model card lists CC BY-NC-SA, so it is not a default candidate. |
| Meta MMS-TTS | Broad language coverage, but model card lists CC-BY-NC-4.0. |
| Silero TTS | Good Russian features and CPU performance, but the convenient runtime is PyTorch-first and many TTS models are non-commercial. |
| XTTS/F5/Fish/Dia | Heavier runtime and not aligned with first-pass CPU-only Rust/sherpa-onnx scope. |

## API Metadata Requirement

Every configured voice must include:

```json
{
  "id": "ru",
  "language": "ru",
  "backend": "sherpa-vits-piper",
  "model": "vits-piper-ru_RU-dmitri-medium",
  "speaker_id": 0,
  "speaker_name": "dmitri",
  "license": "see-model-card",
  "source_url": "https://huggingface.co/rhasspy/piper-voices/blob/main/ru/ru_RU/dmitri/medium/MODEL_CARD"
}
```

The service should fail readiness if a configured voice is missing required
license/provenance metadata.
