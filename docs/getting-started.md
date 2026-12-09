# Getting started

## Prerequisites

- Rust stable (tested with 1.100).
- .NET SDK 8.
- Linux is the only platform verified so far.

## Build and test

```bash
cargo test --workspace          # core, renderer, FFI and MCP
cargo build -p vunes-ffi        # produces target/debug/libvunes_ffi.so
dotnet test dotnet/Vunes.Tests/Vunes.Tests.csproj
```

The C# runtime locates the native library automatically by walking up to
`target/debug` or `target/release`. Override it with:

```bash
export VUNES_NATIVE_LIB=/absolute/path/to/libvunes_ffi.so
```

If the `dotnet` CLI reports a missing ICU package:

```bash
export DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1
```

## Run the sample

```bash
dotnet run --project dotnet/Vunes.Samples.Hello
```

It creates an engine, spawns two entities, ticks 60 frames and prints the
serialized scene.

## Create a project

A project is a directory with `vunes.project.json` and a scenes directory:

```json
{
  "format": "vunes.project/v1",
  "name": "My Game",
  "version": "0.1.0",
  "scenes_dir": "scenes",
  "scripts_dir": "scripts",
  "main_scene": "main.vscene"
}
```

Copy `samples/hello-vunes` as a starting point. Scene files are validated on
load; ids must be unique and names non-empty.

## Use the MCP server

Build it and point any MCP-compatible client at the binary:

```bash
cargo build -p vunes-mcp
```

```json
{
  "mcpServers": {
    "vunes": {
      "command": "/absolute/path/to/target/debug/vunes-mcp",
      "args": []
    }
  }
}
```

See [mcp.md](mcp.md) for the tool list and the confirmation policy.

## Next steps

- Read [architecture.md](architecture.md) for the layer boundaries.
- Read [csharp-api.md](csharp-api.md) for the runtime API.
- Check [roadmap.md](roadmap.md) before starting a subsystem.
