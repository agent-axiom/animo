#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODELS_DIR="${ANIMO_MODELS_DIR:-"$ROOT_DIR/var/models"}"

require_file() {
  local file="$1"
  if [[ ! -f "$file" ]]; then
    echo "missing required model file: $file" >&2
    exit 1
  fi
}

require_dir() {
  local dir="$1"
  if [[ ! -d "$dir" ]]; then
    echo "missing required model directory: $dir" >&2
    exit 1
  fi
}

require_dir "$MODELS_DIR/kokoro-int8-multi-lang-v1_1"
require_file "$MODELS_DIR/kokoro-int8-multi-lang-v1_1/model.int8.onnx"
require_file "$MODELS_DIR/kokoro-int8-multi-lang-v1_1/voices.bin"
require_file "$MODELS_DIR/kokoro-int8-multi-lang-v1_1/tokens.txt"

require_dir "$MODELS_DIR/vits-piper-ru_RU-dmitri-medium"
require_file "$MODELS_DIR/vits-piper-ru_RU-dmitri-medium/model.onnx"
require_file "$MODELS_DIR/vits-piper-ru_RU-dmitri-medium/tokens.txt"

echo "model layout verified at $MODELS_DIR"
