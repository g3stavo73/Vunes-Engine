#!/usr/bin/env python3
"""Consulta o GLM-5.3-Flash (Z.ai ou OpenRouter) como terceira opiniao.

A chave vem de GLM_API_KEY, ZAI_API_KEY ou OPENROUTER_API_KEY, ou do arquivo
~/.vunes/glm.key. O endpoint e' OpenAI-compatible.

Uso:
    ./scripts/ask-glm.py "sua pergunta"
    ./scripts/ask-glm.py --files AGENTS.md,README.md "revise isso"
    echo "pergunta" | ./scripts/ask-glm.py -

Variaveis: GLM_API_KEY, GLM_BASE_URL, GLM_MODEL.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTEXT_FILE = ROOT / ".openhands" / "glm" / "context.md"
TRANSCRIPT_FILE = ROOT / ".openhands" / "glm" / "transcript.md"
KEY_FILE = pathlib.Path.home() / ".vunes" / "glm.key"
BLOCKED_DIRS = {".git", "node_modules", "build", "dist", ".venv", "venv", "__pycache__", "target"}
MAX_FILE_BYTES = 120_000

ZAI_BASE = "https://api.z.ai/api/paas/v4"
OPENROUTER_BASE = "https://openrouter.ai/api/v1"
ZAI_MODEL = "glm-5.3-flash"
OPENROUTER_MODEL = "z-ai/glm-5.3-flash"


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


def load_credentials() -> tuple[str, str, str]:
    """Returns (api_key, base_url, model)."""
    key = ""
    source = ""
    for name in ("GLM_API_KEY", "ZAI_API_KEY", "OPENROUTER_API_KEY"):
        value = os.environ.get(name, "").strip()
        if value:
            key, source = value, name
            break
    if not key and KEY_FILE.exists():
        key, source = KEY_FILE.read_text(encoding="utf-8").strip(), "~/.vunes/glm.key"

    if not key:
        raise SystemExit(
            "chave do GLM ausente. Defina GLM_API_KEY ou grave a chave em "
            f"{KEY_FILE} (chmod 600)."
        )

    base = os.environ.get("GLM_BASE_URL", "").strip()
    model = os.environ.get("GLM_MODEL", "").strip()
    if not base:
        use_openrouter = source == "OPENROUTER_API_KEY" or key.startswith("sk-or-")
        base = OPENROUTER_BASE if use_openrouter else ZAI_BASE
    if not model:
        model = OPENROUTER_MODEL if "openrouter" in base else ZAI_MODEL
    return key, base.rstrip("/"), model


def ask(base: str, key: str, model: str, prompt: str, max_tokens: int, temperature: float) -> str:
    body = {
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "max_tokens": max_tokens,
        "temperature": temperature,
        "stream": False,
    }
    request = urllib.request.Request(
        f"{base}/chat/completions",
        data=json.dumps(body, ensure_ascii=False).encode("utf-8"),
        headers={
            "Content-Type": "application/json",
            "Authorization": f"Bearer {key}",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=300) as response:
            payload = json.load(response)
    except urllib.error.HTTPError as error:
        detail = error.read().decode("utf-8", "replace")[:600]
        raise SystemExit(f"GLM HTTP {error.code}: {detail}")
    except urllib.error.URLError as error:
        raise SystemExit(f"falha de rede ao chamar o GLM: {error.reason}")

    choices = payload.get("choices") or []
    if not choices:
        raise SystemExit(f"resposta sem choices: {json.dumps(payload)[:400]}")
    return (choices[0].get("message", {}).get("content") or "").strip()


def main() -> int:
    parser = argparse.ArgumentParser(description="Pergunta ao GLM-5.3-Flash (terceira opiniao).")
    parser.add_argument("prompt", nargs="*", help="Pergunta; use '-' para ler de stdin.")
    parser.add_argument("--files", default="", help="Arquivos do repo para anexar, separados por virgula.")
    parser.add_argument("--max-tokens", type=int, default=2048)
    parser.add_argument("--temperature", type=float, default=0.3)
    parser.add_argument("--no-context", action="store_true", help="Nao injeta o contexto fixo do time.")
    args = parser.parse_args()

    if not args.prompt:
        parser.error("informe a pergunta")
    prompt = sys.stdin.read() if args.prompt == ["-"] else " ".join(args.prompt)
    prompt = prompt.strip()
    if not prompt:
        parser.error("pergunta vazia")

    parts: list[str] = []
    if CONTEXT_FILE.exists() and not args.no_context:
        parts.append(CONTEXT_FILE.read_text(encoding="utf-8").strip())
    for rel in filter(None, (name.strip() for name in args.files.split(","))):
        parts.append(f"### Arquivo: {rel}\n\n```\n{read_repo_file(rel)}\n```")
    parts.append(prompt)
    full_prompt = "\n\n---\n\n".join(parts)

    key, base, model = load_credentials()
    answer = ask(base, key, model, full_prompt, args.max_tokens, args.temperature)
    print(answer)

    with TRANSCRIPT_FILE.open("a", encoding="utf-8") as transcript:
        stamp = dt.datetime.now().isoformat(timespec="seconds")
        transcript.write(
            f"\n## {stamp} [{model} @ {base}]\n\n**Pergunta:**\n\n{full_prompt}\n\n**Resposta:**\n\n{answer}\n"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
