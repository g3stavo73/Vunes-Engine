# ADR 0004 — JSON scene format with explicit versions

Status: accepted (2026-12-09)

## Context

Scenes must be readable by humans, the editor and AI agents, and must reject
corrupt data before it reaches the runtime.

## Decision

Use JSON documents tagged `vunes.scene/v1` and `vunes.project/v1`. Entity ids
are stable `u64` values. Validation is mandatory on load: unique ids, non-empty
names, finite floats, positive sprite sizes, safe relative paths.

## Consequences

- Agents can inspect and edit scenes with standard tooling.
- JSON is larger than a binary format; a binary format can be added later behind
  the same in-memory model.
- Format changes require a new version tag and a migration path.
