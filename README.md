# Vunes Engine

Vunes Engine is an independent, lightweight 2D game engine. The runtime core is
written in Rust; games are written in C#; projects are edited with a native
desktop editor (milestone 3) and can be inspected or modified by AI agents
through a dedicated MCP server.

> Status: **v0.1 foundation**. The core, the C ABI, the C# runtime, the software
> renderer and the MCP server are implemented and tested. Window/GPU backends,
> C# script loading and the editor are not implemented yet. See
> [docs/roadmap.md](docs/roadmap.md) for the exact state.

## What works today

| Area | State |
| --- | --- |
| Entity/component world with stable ids | Implemented, tested |
| Scene format `vunes.scene/v1` (JSON) | Implemented, validated, tested |
| Project format `vunes.project/v1` | Implemented, validated, tested |
| Time, fixed timestep, input state, asset registry | Implemented, tested |
| Software 2D renderer (rotated quads, alpha, z-order, clipping) | Implemented, tested |
| C ABI (`libvunes_ffi`) | Implemented, panic-safe, tested |
| C# runtime (`Vunes.Runtime`, P/Invoke) | Implemented, 6 xunit tests |
| MCP server (`vunes-mcp`, stdio) | 8 tools, 3 resources, 7 end-to-end tests |
| Window/GPU backend, audio, physics, editor, C# script host | Not started |

## Repository layout

```
crates/vunes-core      entities, scenes, time, input, assets, project model
crates/vunes-render    Renderer2D trait + software reference backend
crates/vunes-ffi       C ABI consumed by the C# runtime
crates/vunes-mcp       MCP stdio server
dotnet/Vunes.Runtime   C# API over the native engine
dotnet/Vunes.Tests     xunit tests for the C# API
dotnet/Vunes.Samples.Hello  headless sample
samples/hello-vunes    sample project files
docs/                  architecture, guides, ADRs, roadmap, team
```

## Quick start

Requirements: Rust stable and .NET SDK 8.

```bash
# Rust core, renderer, FFI and MCP tests
cargo test --workspace

# Native library used by the C# runtime
cargo build -p vunes-ffi

# C# runtime tests and sample
dotnet test dotnet/Vunes.Tests/Vunes.Tests.csproj
dotnet run --project dotnet/Vunes.Samples.Hello
```

If .NET cannot find ICU on Linux, run the CLI with
`DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1`. The built applications already set
`InvariantGlobalization`.

## Documentation

- [Architecture](docs/architecture.md)
- [Getting started](docs/getting-started.md)
- [C# API](docs/csharp-api.md)
- [MCP integration](docs/mcp.md)
- [Roadmap](docs/roadmap.md)
- [Team and review process](docs/team.md)
- [Architecture decision records](docs/adr/)

## License

Apache-2.0. See [LICENSE](LICENSE).
