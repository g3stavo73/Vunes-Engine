#!/usr/bin/env python3
"""Consulta o Qwen local (llama-server, OpenAI-compatible) como terceira opiniao.

Modelo padrao: Qwen2.5-Coder-14B-Instruct Q4_K_M, 100% local e gratis.
O llama-server nao tem tool calling aqui, entao anexe os arquivos relevantes
com --files; o modelo recebe um snapshot somente leitura.

Uso:
    ./scripts/ask-qwen.py "sua pergunta"
    ./scripts/ask-qwen.py --files AGENTS.md,README.md "revise isso"
    echo "pergunta" | ./scripts/ask-qwen.py -

Variaveis: QWEN_MODEL, QWEN_PORT, LLAMA_SERVER, LLAMA_CLI.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import subprocess
import sys
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTEXT_FILE = ROOT / ".openhands" / "qwen" / "context.md"
TRANSCRIPT_FILE = ROOT / ".openhands" / "qwen" / "transcript.md"
SERVER_SCRIPT = ROOT / "scripts" / "qwen-server.sh"

DEFAULT_MODEL = "/var/tmp/models/qwen2.5-coder-14b-q4km.gguf"
BLOCKED_DIRS = {".git", "node_modules", "build", "dist", ".venv", "venv", "__pycache__"}
MAX_FILE_BYTES = 120_000


def read_repo_file(rel: str) -> str:
    path = (ROOT / rel).resolve()
    if ROOT not in path.parents:
        raise SystemExit(f"caminho fora do repositorio: {rel}")
    if any(part in BLOCKED_DIRS for part in path.relative_to(ROOT).parts):
        raise SystemExit(f"arquivo bloqueado: {rel}")
    data = path.read_bytes()
    if len(data) > MAX_FILE_BYTES or b"\x00" in data[:1024]:
        raise SystemExit(f"arquivo binario ou grande demais: {rel}")
    return data.decode("utf-8", "replace")


def server_url(port: str) -> str:
    return f"http://127.0.0.1:{port}"


def ensure_server(port: str, model: str) -> None:
    health = server_url(port) + "/health"
    for attempt in range(120):
        try:
            with urllib.request.urlopen(health, timeout=2) as response:
                if response.status == 200:
                    return
        except (urllib.error.URLError, TimeoutError):
            pass
        if attempt == 0:
            print("[qwen] subindo llama-server...", file=sys.stderr)
            subprocess.run(
                ["bash", str(SERVER_SCRIPT), "start"],
                check=True,
                env={**os.environ, "QWEN_MODEL": model, "QWEN_PORT": port},
            )
        time.sleep(2)
    raise SystemExit("llama-server nao respondeu; veja /var/tmp/qwen-server-*.log")


def ask(port: str, model: str, prompt: str, n_predict: int) -> str:
    body = {
        "model": pathlib.Path(model).name,
        "messages": [{"role": "user", "content": prompt}],
        "temperature": 0.4,
        "max_tokens": n_predict,
        "stream": False,
    }
    request = urllib.request.Request(
        server_url(port) + "/v1/chat/completions",
        data=json.dumps(body, ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=1800) as response:
        payload = json.load(response)
    return payload["choices"][0]["message"]["content"].strip()


def main() -> int:
    parser = argparse.ArgumentParser(description="Pergunta ao Qwen local (terceira opiniao).")
    parser.add_argument("prompt", nargs="*", help="Pergunta; use '-' para ler de stdin.")
    parser.add_argument("--files", default="", help="Arquivos do repo para anexar, separados por virgula.")
    parser.add_argument("--model", default=os.environ.get("QWEN_MODEL", DEFAULT_MODEL))
    parser.add_argument("--port", default=os.environ.get("QWEN_PORT", "8081"))
    parser.add_argument("--n-predict", type=int, default=1024)
    args = parser.parse_args()

    if not args.prompt:
        parser.error("informe a pergunta")
    prompt = sys.stdin.read() if args.prompt == ["-"] else " ".join(args.prompt)
    prompt = prompt.strip()
    if not prompt:
        parser.error("pergunta vazia")

    parts: list[str] = []
    if CONTEXT_FILE.exists():
        parts.append(CONTEXT_FILE.read_text(encoding="utf-8").strip())
    for rel in filter(None, (name.strip() for name in args.files.split(","))):
        parts.append(f"### Arquivo: {rel}\n\n```\n{read_repo_file(rel)}\n```")
    parts.append(prompt)
    full_prompt = "\n\n---\n\n".join(parts)

    ensure_server(args.port, args.model)
    answer = ask(args.port, args.model, full_prompt, args.n_predict)
    print(answer)

    with TRANSCRIPT_FILE.open("a", encoding="utf-8") as transcript:
        stamp = dt.datetime.now().isoformat(timespec="seconds")
        transcript.write(f"\n## {stamp} [qwen-local]\n\n**Pergunta:**\n\n{full_prompt}\n\n**Resposta:**\n\n{answer}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
