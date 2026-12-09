# ADR 0001 — Rust core, C# front end, C ABI bridge

Status: accepted (2026-12-09)

## Context

The engine core must be Rust and game code must be C#. The bridge can be either
a C ABI with P/Invoke or an embedded CoreCLR hosted by Rust.

Gemini recommended embedding CoreCLR because bidirectional calls and script hot
reload are easier once the host exists. That approach requires `hostfxr`,
runtime configuration, assembly loading and careful GC interop before any
gameplay code exists.

## Decision

Use a C ABI (`libvunes_ffi`) and P/Invoke from `Vunes.Runtime`. The C# side
drives the frame loop and calls the engine; the engine does not call back into
C# in v0.1.

## Consequences

- The bridge is testable headless and ships in days, not weeks.
- Rust cannot invoke C# lifecycle callbacks yet; scripts are scene data only.
- Moving to CoreCLR embedding later is a contained change behind
  `Vunes.Runtime` and the FFI crate; ADR 0001 is revisited in M2.
