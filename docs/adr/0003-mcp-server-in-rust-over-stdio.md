# ADR 0003 — MCP server in Rust over stdio

Status: accepted (2026-12-09)

## Context

MCP clients launch a server process and speak newline-delimited JSON-RPC 2.0
over stdio. The server needs the same validation rules as the engine.

## Decision

Implement `vunes-mcp` as a small Rust binary that depends on `vunes-core` for
scene and project models. Tools are engine-specific (project info, scenes,
entities), not generic filesystem commands. Every write requires
`confirm: true`, revalidates before saving and writes atomically.

## Consequences

- One validation implementation for runtime and agents.
- No async runtime or framework dependency; the protocol surface is explicit.
- The server is a separate process and cannot corrupt a running editor.
