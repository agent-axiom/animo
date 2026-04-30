#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODELS_DIR="${ANIMO_MODELS_DIR:-"$ROOT_DIR/var/models"}"
mkdir -p "$MODELS_DIR"

download_and_extract() {
  local name="$1"
  local url="$2"
  local archive="$MODELS_DIR/$name.tar.bz2"

  if [[ -d "$MODELS_DIR/$name" ]]; then
    echo "$name already exists at $MODELS_DIR/$name"
    return
  fi

  echo "Downloading $name"
  curl -L --fail --show-error --output "$archive" "$url"
  tar -xjf "$archive" -C "$MODELS_DIR"
  rm -f "$archive"
}

download_and_extract \
  "kokoro-int8-multi-lang-v1_1" \
  "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-int8-multi-lang-v1_1.tar.bz2"

download_and_extract \
  "vits-piper-ru_RU-dmitri-medium" \
  "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-ru_RU-dmitri-medium.tar.bz2"

"$ROOT_DIR/scripts/verify-models.sh"
