//! Built-in MCP resources: format documentation agents can read.

use serde_json::{json, Value};
use vunes_core::{PROJECT_FORMAT, SCENE_FORMAT, VERSION};

const SCENE_SCHEMA: &str = r#"# Vunes scene format (`vunes.scene/v1`)

```json
{
  "format": "vunes.scene/v1",
  "name": "main",
  "entities": [
    {
      "id": 1,
      "name": "Player",
      "transform": { "position": { "x": 0.0, "y": 0.0 }, "rotation": 0.0, "scale": { "x": 1.0, "y": 1.0 } },
      "sprite": { "texture": "player.png", "size": { "x": 32.0, "y": 32.0 }, "layer": 0, "color": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 }, "visible": true },
      "script": { "assembly": "Game.dll", "type_name": "Game.Player" }
    }
  ]
}
```

Rules: `id` is unique and stable; `name` is non-empty; floats must be finite;
`sprite.size` must be positive; unknown formats are rejected.
"#;

const PROJECT_SCHEMA: &str = r#"# Vunes project format (`vunes.project/v1`)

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

Directories are relative and may not contain `..`, absolute paths or backslashes.
`main_scene` must end with `.vscene`.
"#;

pub fn list() -> Value {
    json!({
        "resources": [
            { "uri": "vunes://schema/scene", "name": "Scene format", "mimeType": "text/markdown" },
            { "uri": "vunes://schema/project", "name": "Project format", "mimeType": "text/markdown" },
            { "uri": "vunes://engine/version", "name": "Engine version", "mimeType": "text/plain" }
        ]
    })
}

pub fn read(uri: &str) -> Result<Value, String> {
    let (mime, text) = match uri {
        "vunes://schema/scene" => ("text/markdown", SCENE_SCHEMA.to_string()),
        "vunes://schema/project" => ("text/markdown", PROJECT_SCHEMA.to_string()),
        "vunes://engine/version" => (
            "text/plain",
            format!("vunes {VERSION} (scene {SCENE_FORMAT}, project {PROJECT_FORMAT})"),
        ),
        other => return Err(format!("unknown resource: {other}")),
    };
    Ok(json!({ "contents": [{ "uri": uri, "mimeType": mime, "text": text }] }))
}
