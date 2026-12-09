# ADR 0002 — Software 2D renderer first

Status: accepted (2026-12-09)

## Context

A GPU backend (wgpu/SDL3) cannot be verified in the headless CI environment
used for the foundation, and its API churn would dominate early development.

## Decision

Define `Renderer2D` in `vunes-render` and implement a deterministic software
backend first: rotated quads, alpha blending, z-order and clipping, all covered
by pixel-level tests. GPU backends implement the same trait later.

## Consequences

- Rendering logic is verifiable in CI with exact pixels.
- No window or GPU output in v0.1; textures are tinted quads until M1.
- The trait is the compatibility boundary, so the GPU backend does not change
  scene, C# or MCP APIs.
