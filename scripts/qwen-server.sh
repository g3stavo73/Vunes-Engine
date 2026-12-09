#!/usr/bin/env bash
# Gerencia o llama-server local do Qwen (OpenAI-compatible).
set -euo pipefail

MODEL="${QWEN_MODEL:-/var/tmp/models/qwen2.5-coder-14b-q4km.gguf}"
PORT="${QWEN_PORT:-8081}"
SERVER="${LLAMA_SERVER:-/var/tmp/llama/llama-b13091/llama-server}"
PIDFILE="/var/tmp/qwen-server-${PORT}.pid"
LOGFILE="/var/tmp/qwen-server-${PORT}.log"

health() { curl -s -o /dev/null -w '%{http_code}' -m 2 "http://127.0.0.1:${PORT}/health" 2>/dev/null || true; }

case "${1:-status}" in
  start)
    if [ "$(health)" = "200" ]; then echo "ja rodando na porta ${PORT}"; exit 0; fi
    nohup "$SERVER" -m "$MODEL" --host 127.0.0.1 --port "$PORT" -c 8192 -t "${QWEN_THREADS:-4}" --no-warmup > "$LOGFILE" 2>&1 &
    echo $! > "$PIDFILE"
    echo "iniciando ${MODEL} na porta ${PORT} (log: ${LOGFILE})"
    ;;
  stop)
    if [ -f "$PIDFILE" ]; then kill "$(cat "$PIDFILE")" 2>/dev/null || true; rm -f "$PIDFILE"; echo "parado"; else echo "sem pidfile"; fi
    ;;
  status)
    echo "http=$(health) pid=$(cat "$PIDFILE" 2>/dev/null || echo -)"
    ;;
  *)
    echo "uso: $0 {start|stop|status}" >&2; exit 2
    ;;
esac
