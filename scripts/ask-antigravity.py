#!/usr/bin/env python3
"""Consulta o Antigravity CLI (`agy`) em modo headless como segunda opiniao.

O `agy` e' o agente oficial do Google Antigravity: roda em modo plano (sem
editar arquivos), le o repositorio e responde. Em ambiente headless ele usa
GEMINI_API_KEY com modelProvider=gemini ou as credenciais salvas por um login
interativo previo (~/.gemini/antigravity-cli/antigravity-oauth-token).

Uso:
    ./scripts/ask-antigravity.py "sua pergunta"
    ./scripts/ask-antigravity.py --files crates/vunes-ffi/src/lib.rs "revise"
    echo "pergunta" | ./scripts/ask-antigravity.py -

Variaveis: GEMINI_API_KEY (obrigatoria em headless), AGY_BIN, AGY_MODEL.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTEXT_FILE = ROOT / ".openhands" / "antigravity" / "context.md"
TRANSCRIPT_FILE = ROOT / ".openhands" / "antigravity" / "transcript.md"
BLOCKED_DIRS = {".git", "node_modules", "build", "dist", ".venv", "venv", "__pycache__", "target"}
MAX_FILE_BYTES = 120_000


def find_agy() -> str:
    override = os.environ.get("AGY_BIN", "").strip()
    if override:
        return override
    found = shutil.which("agy")
    if found:
        return found
    fallback = pathlib.Path.home() / ".local" / "bin" / "agy"
    if fallback.exists():
        return str(fallback)
    raise SystemExit("agy nao encontrado. Instale com: bash <(curl -fsSL https://antigravity.google/cli/install.sh)")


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


def main() -> int:
    parser = argparse.ArgumentParser(description="Pergunta ao Antigravity CLI (segunda opiniao).")
    parser.add_argument("prompt", nargs="*", help="Pergunta; use '-' para ler de stdin.")
    parser.add_argument("--files", default="", help="Arquivos do repo para anexar, separados por virgula.")
    parser.add_argument("--mode", default="plan", choices=["plan", "accept-edits", "auto"])
    parser.add_argument("--model", default=os.environ.get("AGY_MODEL", ""))
    parser.add_argument("--timeout", type=int, default=300)
    parser.add_argument("--no-context", action="store_true")
    parser.add_argument("--interactive", action="store_true", help="Permite o fluxo de login OAuth do agy (precisa de terminal).")
    args = parser.parse_args()

    if not args.prompt:
        parser.error("informe a pergunta")
    prompt = sys.stdin.read() if args.prompt == ["-"] else " ".join(args.prompt)
    prompt = prompt.strip()
    if not prompt:
        parser.error("pergunta vazia")

    cached_token = pathlib.Path.home() / ".gemini" / "antigravity-cli" / "antigravity-oauth-token"
    if not os.environ.get("GEMINI_API_KEY") and not cached_token.exists() and not args.interactive:
        raise SystemExit(
            "GEMINI_API_KEY ausente. Em headless o agy exige a chave "
            "(export GEMINI_API_KEY=...) ou um login interativo previo. "
            "Use --interactive para tentar o login OAuth."
        )

    parts: list[str] = []
    if CONTEXT_FILE.exists() and not args.no_context:
        parts.append(CONTEXT_FILE.read_text(encoding="utf-8").strip())
    attached = [name.strip() for name in args.files.split(",") if name.strip()]
    for rel in attached:
        parts.append(f"### Arquivo: {rel}\n\n```\n{read_repo_file(rel)}\n```")
    if attached:
        parts.append("Analise apenas o conteúdo dos arquivos anexados; não use ferramentas de leitura nem execute comandos.")
    parts.append(prompt)
    full_prompt = "\n\n---\n\n".join(parts)

    command = [find_agy(), "-p", full_prompt, "--output-format", "json", "--mode", args.mode]
    if args.model:
        command += ["--model", args.model]
    if os.environ.get("GEMINI_API_KEY"):
        command += ["--settings", json.dumps({"modelProvider": "gemini"})]

    try:
        result = subprocess.run(
            command,
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=args.timeout,
        )
    except subprocess.TimeoutExpired:
        raise SystemExit(f"agy excedeu {args.timeout}s")

    payload: dict = {}
    for line in reversed(result.stdout.strip().splitlines()):
        try:
            payload = json.loads(line)
            break
        except json.JSONDecodeError:
            continue

    response = (payload.get("response") or "").strip()
    status = payload.get("status") or ("ok" if result.returncode == 0 else "error")
    if result.returncode != 0 or status.upper() == "ERROR" or not response:
        error = payload.get("error") or result.stderr.strip()[-800:] or "sem resposta"
        raise SystemExit(f"agy falhou ({status}): {error}")

    print(response)
    with TRANSCRIPT_FILE.open("a", encoding="utf-8") as transcript:
        stamp = dt.datetime.now().isoformat(timespec="seconds")
        transcript.write(f"\n## {stamp} [antigravity {args.mode}]\n\n**Pergunta:**\n\n{full_prompt}\n\n**Resposta:**\n\n{response}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
