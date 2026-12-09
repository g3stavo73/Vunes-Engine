#!/usr/bin/env bash
# Baixa o llama.cpp e o modelo Qwen local se ainda nao existirem.
set -euo pipefail

LLAMA_DIR="/var/tmp/llama/llama-b13091"
LLAMA_URL="https://github.com/ggml-org/llama.cpp/releases/download/b13091/llama-b13091-bin-ubuntu-x64.tar.gz"
MODEL_DIR="/var/tmp/models"
MODEL="$MODEL_DIR/qwen2.5-coder-14b-q4km.gguf"
MODEL_URL="https://huggingface.co/bartowski/Qwen2.5-Coder-14B-Instruct-GGUF/resolve/main/Qwen2.5-Coder-14B-Instruct-Q4_K_M.gguf"

mkdir -p "$MODEL_DIR" /var/tmp/llama

if [ ! -x "$LLAMA_DIR/llama-server" ]; then
  echo "baixando llama.cpp..."
  curl -fL --retry 5 "$LLAMA_URL" -o /var/tmp/llama/llama.tar.gz
  tar xzf /var/tmp/llama/llama.tar.gz -C /var/tmp/llama
fi

if [ ! -f "$MODEL" ]; then
  echo "baixando Qwen2.5-Coder-14B Q4_K_M (8.4 GiB)..."
  curl -fL --http1.1 --retry 5 --retry-all-errors -C - "$MODEL_URL" -o "$MODEL"
fi

echo "pronto: $LLAMA_DIR/llama-server + $MODEL"
