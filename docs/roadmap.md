# Roadmap

Status is honest: only what is listed as done has automated tests.

## M0 — Foundation (done, 2026-12-09)

- Rust workspace: core, renderer, FFI, MCP.
- Entity/component world with stable ids and `hecs` storage.
- Scene (`vunes.scene/v1`) and project (`vunes.project/v1`) formats with validation.
- Time, fixed timestep, input state, asset registry.
- Software 2D renderer with rotation, alpha blending, z-order and clipping.
- Panic-safe C ABI and a documented C# runtime.
- MCP server with 8 tools and 3 resources; confirmation-gated atomic writes.
- 52 Rust tests and 6 C# tests.

## M1 — Runtime shell

- Window and input backend (winit or SDL3; decision pending).
- GPU renderer implementing `Renderer2D`; keep the software backend for CI.
- Texture loading and sprite atlases.
- Audio playback.
- Player executable that loads a project and runs its main scene.

Exit criteria: a playable sample on Linux, with the software backend still
tested in CI.

## M2 — C# scripting host

- Load a game assembly and instantiate scripts referenced by scenes.
- Lifecycle callbacks (`Start`, `Update`, `Draw`).
- Script hot reload (only after the basic host is stable).
- Decide whether the host stays P/Invoke or moves to CoreCLR embedding
  (revisit ADR 0001).

## M3 — Editor

- Avalonia desktop application.
- Viewport, scene hierarchy, inspector, asset browser, console.
- Editor talks to the engine through a documented interface, not private APIs.
- No decorative controls: every visible control performs a real action.

## M4 — MCP expansion

- Asset inspection, script creation, build and test execution.
- Compiler and runtime diagnostics as resources.
- Per-tool permission scopes and audit output.

## M5 — Distribution

- Packages for Windows, Linux and macOS; CI matrix on all three.
- Project templates and `vunes new`.
- Versioned format migrations.

## Explicitly out of scope for now

Physics solvers, 3D rendering, consoles, mobile and networking. Revisit only
with a concrete game that needs them.
