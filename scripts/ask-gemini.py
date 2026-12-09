#!/usr/bin/env python3
"""Consulta o Gemini como parceiro tecnico do projeto Vunes-Engine.

O Gemini recebe ferramentas para listar, ler e buscar arquivos do repositorio,
entao pode inspecionar o codigo antes de opinar.

Uso:
    ./scripts/ask-gemini.py "sua pergunta"
    echo "contexto + pergunta" | ./scripts/ask-gemini.py -
    ./scripts/ask-gemini.py --no-repo-access "pergunta"
    ./scripts/ask-gemini.py --model gemini-2.5-flash "pergunta"

A chave vem de GEMINI_API_KEY ou de ~/.vunes/gemini.key (fora do repositorio).
O contexto fixo do time fica em .openhands/gemini/context.md e e' enviado
junto com a pergunta. Cada consulta e' registrada em
.openhands/gemini/transcript.md.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import re
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTEXT_FILE = ROOT / ".openhands" / "gemini" / "context.md"
TRANSCRIPT_FILE = ROOT / ".openhands" / "gemini" / "transcript.md"
KEY_FILE = pathlib.Path.home() / ".vunes" / "gemini.key"

DEFAULT_MODELS = ["gemini-3.8-flash", "gemini-2.5-flash", "gemini-3-flash-preview"]
ENDPOINT = "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"

BLOCKED_DIRS = {".git", "node_modules", "build", "dist", ".venv", "venv", "__pycache__"}
BLOCKED_SUFFIXES = {".key", ".pem", ".p12", ".pfx", ".gguf", ".bin"}
MAX_FILE_BYTES = 200_000
MAX_LINES = 400

TOOL_DECLS = [
    {
        "name": "list_files",
        "description": "Lista arquivos e diretorios do repositorio (ate 3 niveis).",
        "parameters": {
            "type": "OBJECT",
            "properties": {"path": {"type": "STRING", "description": "Diretorio relativo. Padrao: raiz."}},
        },
    },
    {
        "name": "read_file",
        "description": "Le um arquivo de texto do repositorio, com numeros de linha.",
        "parameters": {
            "type": "OBJECT",
            "properties": {
                "path": {"type": "STRING", "description": "Caminho relativo a raiz do repositorio."},
                "start_line": {"type": "INTEGER", "description": "Primeira linha (1-based). Padrao 1."},
                "end_line": {"type": "INTEGER", "description": "Ultima linha. Padrao start_line+399."},
            },
            "required": ["path"],
        },
    },
    {
        "name": "grep",
        "description": "Busca uma expressao regular nos arquivos de texto do repositorio.",
        "parameters": {
            "type": "OBJECT",
            "properties": {
                "pattern": {"type": "STRING", "description": "Expressao regular (Python)."},
                "path": {"type": "STRING", "description": "Diretorio relativo. Padrao: raiz."},
            },
            "required": ["pattern"],
        },
    },
]


def load_key() -> str:
    key = os.environ.get("GEMINI_API_KEY", "").strip()
    if not key and KEY_FILE.exists():
        key = KEY_FILE.read_text(encoding="utf-8").strip()
    if not key:
        sys.exit("GEMINI_API_KEY nao definida e ~/.vunes/gemini.key ausente.")
    return key


def _resolve(rel: str) -> pathlib.Path:
    path = (ROOT / rel).resolve()
    if path != ROOT and ROOT not in path.parents:
        raise ValueError(f"caminho fora do repositorio: {rel}")
    return path


def _is_blocked(path: pathlib.Path) -> bool:
    if any(part in BLOCKED_DIRS for part in path.relative_to(ROOT).parts):
        return True
    if path.suffix.lower() in BLOCKED_SUFFIXES:
        return True
    name = path.name.lower()
    return name == ".env" or name.startswith(".env.")


def _read_text(path: pathlib.Path) -> str | None:
    if path.stat().st_size > MAX_FILE_BYTES:
        return None
    data = path.read_bytes()
    if b"\x00" in data[:1024]:
        return None
    return data.decode("utf-8", "replace")


def list_files(path: str = ".") -> str:
    base = _resolve(path)
    if not base.is_dir():
        return f"erro: {path} nao e' diretorio"
    lines: list[str] = []
    for item in sorted(base.rglob("*")):
        rel = item.relative_to(ROOT)
        if len(rel.parts) > 3 or _is_blocked(item):
            continue
        if item.is_dir():
            lines.append(f"{rel}/")
        else:
            lines.append(f"{rel} ({item.stat().st_size} bytes)")
        if len(lines) >= 300:
            lines.append("... (truncado)")
            break
    return "\n".join(lines) or "(vazio)"


def read_file(path: str, start_line: int = 1, end_line: int | None = None) -> str:
    target = _resolve(path)
    if not target.is_file():
        return f"erro: {path} nao existe"
    if _is_blocked(target):
        return f"erro: acesso negado a {path}"
    text = _read_text(target)
    if text is None:
        return f"erro: {path} e' binario ou grande demais"
    lines = text.splitlines()
    start = max(1, int(start_line))
    end = min(len(lines), int(end_line) if end_line else start + MAX_LINES - 1)
    chunk = lines[start - 1 : end]
    body = "\n".join(f"{start + i:>5} | {line}" for i, line in enumerate(chunk))
    if end < len(lines):
        body += f"\n... ({len(lines) - end} linhas restantes)"
    return body or "(arquivo vazio)"


def grep(pattern: str, path: str = ".") -> str:
    base = _resolve(path)
    try:
        regex = re.compile(pattern)
    except re.error as error:
        return f"erro de regex: {error}"
    hits: list[str] = []
    for item in sorted(base.rglob("*")):
        if not item.is_file() or _is_blocked(item):
            continue
        text = _read_text(item)
        if text is None:
            continue
        for number, line in enumerate(text.splitlines(), 1):
            if regex.search(line):
                hits.append(f"{item.relative_to(ROOT)}:{number}: {line.strip()[:200]}")
                if len(hits) >= 100:
                    return "\n".join(hits) + "\n... (truncado)"
    return "\n".join(hits) or "(nenhum resultado)"


def dispatch(name: str, args: dict) -> str:
    if name == "list_files":
        return list_files(args.get("path", "."))
    if name == "read_file":
        return read_file(args.get("path", ""), args.get("start_line", 1), args.get("end_line"))
    if name == "grep":
        return grep(args.get("pattern", ""), args.get("path", "."))
    return f"erro: ferramenta desconhecida {name}"


def post(model: str, contents: list[dict], key: str, temperature: float, tools: bool) -> dict:
    payload: dict = {
        "contents": contents,
        "generationConfig": {"temperature": temperature, "maxOutputTokens": 8192, "topP": 0.95},
    }
    if tools:
        payload["tools"] = [{"functionDeclarations": TOOL_DECLS}]
    request = urllib.request.Request(
        ENDPOINT.format(model=model) + f"?key={key}",
        data=json.dumps(payload, ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=240) as response:
        return json.load(response)


def consult(model: str, prompt: str, key: str, temperature: float, tools: bool, max_turns: int) -> str:
    contents: list[dict] = [{"role": "user", "parts": [{"text": prompt}]}]
    for _ in range(max_turns):
        payload = post(model, contents, key, temperature, tools)
        candidates = payload.get("candidates") or []
        if not candidates:
            return f"(sem resposta: {json.dumps(payload)[:300]})"
        parts = candidates[0].get("content", {}).get("parts", [])
        calls = [part["functionCall"] for part in parts if "functionCall" in part]
        text = "".join(part.get("text", "") for part in parts).strip()
        contents.append({"role": "model", "parts": parts})
        if not calls:
            return text or "(resposta vazia)"
        responses = []
        for call in calls:
            name = call.get("name", "")
            args = call.get("args") or {}
            print(f"[gemini] {name}({json.dumps(args, ensure_ascii=False)})", file=sys.stderr)
            responses.append(
                {"functionResponse": {"name": name, "response": {"result": dispatch(name, args)}}}
            )
        contents.append({"role": "user", "parts": responses})
    return "(limite de turnos de ferramentas atingido)"


def main() -> int:
    parser = argparse.ArgumentParser(description="Pergunta ao Gemini (segunda opiniao do time).")
    parser.add_argument("prompt", nargs="*", help="Pergunta; use '-' para ler de stdin.")
    parser.add_argument("--model", default=None, help="Modelo especifico (padrao: fallback automatico).")
    parser.add_argument("--temperature", type=float, default=0.6)
    parser.add_argument("--no-context", action="store_true", help="Nao envia o contexto do time.")
    parser.add_argument("--no-repo-access", action="store_true", help="Nao da ao Gemini acesso aos arquivos.")
    parser.add_argument("--max-turns", type=int, default=8, help="Maximo de turnos de ferramentas.")
    args = parser.parse_args()

    if not args.prompt:
        parser.error("informe a pergunta")
    prompt = sys.stdin.read() if args.prompt == ["-"] else " ".join(args.prompt)
    prompt = prompt.strip()
    if not prompt:
        parser.error("pergunta vazia")

    if not args.no_context and CONTEXT_FILE.exists():
        context = CONTEXT_FILE.read_text(encoding="utf-8").strip()
        if context:
            prompt = f"{context}\n\n---\n\n{prompt}"

    key = load_key()
    tools = not args.no_repo_access
    models = [args.model] if args.model else DEFAULT_MODELS
    for model in models:
        try:
            answer = consult(model, prompt, key, args.temperature, tools, args.max_turns)
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")[:200]
            print(f"[{model}] HTTP {error.code}: {detail}", file=sys.stderr)
            continue
        except urllib.error.URLError as error:
            print(f"[{model}] rede: {error.reason}", file=sys.stderr)
            continue

        print(answer)
        with TRANSCRIPT_FILE.open("a", encoding="utf-8") as transcript:
            stamp = dt.datetime.now().isoformat(timespec="seconds")
            transcript.write(f"\n## {stamp} [{model}]\n\n**Pergunta:**\n\n{prompt}\n\n**Resposta:**\n\n{answer}\n")
        return 0

    return 1


if __name__ == "__main__":
    raise SystemExit(main())
