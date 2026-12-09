# MCP integration

`vunes-mcp` is a Model Context Protocol server that speaks newline-delimited
JSON-RPC 2.0 over stdio. It operates on project directories; it is not a generic
filesystem bridge.

```bash
cargo build -p vunes-mcp
target/debug/vunes-mcp --version
```

Client configuration:

```json
{
  "mcpServers": {
    "vunes": { "command": "/absolute/path/to/target/debug/vunes-mcp" }
  }
}
```

## Tools

| Tool | Arguments | Writes | Description |
| --- | --- | --- | --- |
| `vunes_project_info` | `project` | no | Project name, version, main scene and scene list. |
| `vunes_scene_list` | `project` | no | Lists `.vscene` files with sizes. |
| `vunes_scene_read` | `project`, `scene` | no | Returns the normalized, validated scene JSON. |
| `vunes_scene_validate` | `project`, `scene` | no | Returns `{ valid, name, entities }` or an error. |
| `vunes_scene_create` | `project`, `scene`, `confirm` | yes | Creates an empty scene; refuses to overwrite. |
| `vunes_entity_create` | `project`, `scene`, `name`, `x`, `y`, `confirm` | yes | Appends an entity with the next id. |
| `vunes_entity_set_transform` | `project`, `scene`, `entity_id`, `x`, `y`, `rotation`, `scale_x`, `scale_y`, `confirm` | yes | Updates provided transform fields. |
| `vunes_entity_delete` | `project`, `scene`, `entity_id`, `confirm` | yes | Removes an entity. |

Write tools return an error unless `confirm` is the boolean `true`. Successful
writes are atomic (temporary file plus rename) and revalidate the scene before
saving.

## Resources

- `vunes://schema/scene` — scene format documentation and example.
- `vunes://schema/project` — project format documentation.
- `vunes://engine/version` — engine and format versions.

## Security model

- The project path must exist and contain a valid `vunes.project.json`.
- Scene names are validated as relative asset paths, must end with `.vscene`
  and must resolve inside the project's scenes directory (symlinks included).
- Reads are capped at 2 MiB per scene.
- No tool deletes files, overwrites existing scenes or runs arbitrary commands.
- Errors are returned as `isError: true` with a message; the server never
  performs a partial write silently.

## Example session

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"vunes_entity_create","arguments":{"project":"/work/game","scene":"main.vscene","name":"Player","x":10,"y":20,"confirm":true}}}
```

The second call returns a text content block containing
`{"entity_id":1,"entities":1}`.
