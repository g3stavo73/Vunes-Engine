# Architecture

## Layers

```
C# game code ──► Vunes.Runtime (P/Invoke) ──► libvunes_ffi (C ABI) ──► vunes-core
AI agents   ──► vunes-mcp (stdio JSON-RPC) ──────────────────────────► vunes-core
C# game code ──► Vunes.Runtime ──► vunes-render (software backend today)
```

- **vunes-core** has no platform, graphics or FFI dependencies. It can be tested
  headless and is shared by every front end.
- **vunes-render** defines the `Renderer2D` trait. The software backend is the
  reference implementation: deterministic and CI-friendly. GPU backends will
  implement the same trait.
- **vunes-ffi** exposes an opaque `VunesEngine` handle. Every entry point is
  panic-safe, validates pointers and reports failures through
  `vunes_engine_last_error`.
- **Vunes.Runtime** is a thin, documented C# facade. It does not reimplement
  engine logic; it marshals calls and converts errors into `VunesException`.
- **vunes-mcp** is a separate process that reads and writes project files. It
  never links into the editor or the game runtime.

## Data flow of a frame

1. The host (player, editor preview or test) computes `dt` and calls
   `Engine.Tick(dt)`.
2. The native engine advances `Time` and the fixed timestep, returning the
   number of fixed steps to run.
3. C# gameplay code reads input and mutates transforms/sprites through the
   runtime API.
4. The host draws the world. Today this is done in Rust with
   `vunes_render::draw_world` into a `SoftwareRenderer`.

## Ownership and safety

- Entity ids are `u64`, allocated by the engine, stable across serialization.
  `hecs` owns component storage; the engine keeps an id-to-entity index.
- `vunes-core` forbids `unsafe`.
- The FFI layer catches panics at the boundary. Invalid pointers, non-finite
  floats and invalid UTF-8 become errors, never undefined behavior.
- The C# `Engine` is `IDisposable`; use `using`.

## Serialization

Scenes and projects are JSON with explicit format tags
(`vunes.scene/v1`, `vunes.project/v1`). Validation is mandatory on load:
unknown formats, duplicate entity ids, empty names, non-finite transforms and
non-positive sprite sizes are rejected. The MCP server writes files atomically
and refuses writes without `confirm: true`.

## Deliberate non-goals for v0.1

- Reproducing Unity/Godot feature parity.
- Hot-reloading C# assemblies before the scripting host exists.
- Claiming Windows/macOS support before running the test suite there.
- Generic filesystem tools disguised as engine tools in MCP.

## Decisions

See `docs/adr/` for the reasoning behind the C ABI, the software renderer, the
MCP transport and the scene format.
