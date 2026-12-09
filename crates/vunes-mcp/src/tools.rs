//! MCP tools exposed to AI agents.

use crate::project::Project;
use serde_json::{json, Value};
use vunes_core::{EntityRecord, Scene, Transform2D, Vec2, SCENE_FORMAT};

pub fn definitions() -> Value {
    json!([
        {
            "name": "vunes_project_info",
            "description": "Reads vunes.project.json and reports the project name, version, main scene and scene list.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string", "description": "Path to the project directory." } },
                "required": ["project"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_scene_list",
            "description": "Lists .vscene files in the project's scenes directory.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string" } },
                "required": ["project"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_scene_read",
            "description": "Reads and validates a scene, returning its normalized JSON.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "scene": { "type": "string", "description": "Scene file name, e.g. main.vscene." }
                },
                "required": ["project", "scene"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_scene_validate",
            "description": "Validates a scene file and reports errors without modifying it.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string" }, "scene": { "type": "string" } },
                "required": ["project", "scene"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_scene_create",
            "description": "Creates a new empty scene. Requires confirm=true and never overwrites an existing file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "scene": { "type": "string" },
                    "confirm": { "type": "boolean", "description": "Must be true to perform the write." }
                },
                "required": ["project", "scene", "confirm"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_entity_create",
            "description": "Adds an entity to a scene. Requires confirm=true. Writes atomically.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "scene": { "type": "string" },
                    "name": { "type": "string" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "confirm": { "type": "boolean" }
                },
                "required": ["project", "scene", "name", "confirm"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_entity_set_transform",
            "description": "Updates an entity transform in a scene. Requires confirm=true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "scene": { "type": "string" },
                    "entity_id": { "type": "integer" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "rotation": { "type": "number" },
                    "scale_x": { "type": "number" },
                    "scale_y": { "type": "number" },
                    "confirm": { "type": "boolean" }
                },
                "required": ["project", "scene", "entity_id", "confirm"],
                "additionalProperties": false
            }
        },
        {
            "name": "vunes_entity_delete",
            "description": "Deletes an entity from a scene. Requires confirm=true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "scene": { "type": "string" },
                    "entity_id": { "type": "integer" },
                    "confirm": { "type": "boolean" }
                },
                "required": ["project", "scene", "entity_id", "confirm"],
                "additionalProperties": false
            }
        }
    ])
}

pub fn call(name: &str, args: &Value) -> Result<String, String> {
    match name {
        "vunes_project_info" => project_info(args),
        "vunes_scene_list" => scene_list(args),
        "vunes_scene_read" => scene_read(args),
        "vunes_scene_validate" => scene_validate(args),
        "vunes_scene_create" => scene_create(args),
        "vunes_entity_create" => entity_create(args),
        "vunes_entity_set_transform" => entity_set_transform(args),
        "vunes_entity_delete" => entity_delete(args),
        other => Err(format!("unknown tool: {other}")),
    }
}

fn project_info(args: &Value) -> Result<String, String> {
    let project = Project::open(str_arg(args, "project")?)?;
    let scenes = project.list_scenes()?;
    Ok(json!({
        "name": project.config().name,
        "version": project.config().version,
        "main_scene": project.config().main_scene,
        "scenes_dir": project.config().scenes_dir,
        "scenes": scenes.into_iter().map(|(name, size)| json!({"name": name, "bytes": size})).collect::<Vec<_>>()
    })
    .to_string())
}

fn scene_list(args: &Value) -> Result<String, String> {
    let project = Project::open(str_arg(args, "project")?)?;
    let scenes = project.list_scenes()?;
    Ok(json!({
        "scenes": scenes.into_iter().map(|(name, size)| json!({"name": name, "bytes": size})).collect::<Vec<_>>()
    })
    .to_string())
}

fn scene_read(args: &Value) -> Result<String, String> {
    let project = Project::open(str_arg(args, "project")?)?;
    let (_, scene) = project.load_scene(str_arg(args, "scene")?)?;
    scene.to_json().map_err(|error| error.to_string())
}

fn scene_validate(args: &Value) -> Result<String, String> {
    let project = Project::open(str_arg(args, "project")?)?;
    let path = project.existing_scene(str_arg(args, "scene")?)?;
    let json = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    match Scene::from_json(&json) {
        Ok(scene) => Ok(json!({
            "valid": true,
            "name": scene.name,
            "entities": scene.entities.len()
        })
        .to_string()),
        Err(error) => Ok(json!({ "valid": false, "error": error.to_string() }).to_string()),
    }
}

fn scene_create(args: &Value) -> Result<String, String> {
    require_confirm(args)?;
    let project = Project::open(str_arg(args, "project")?)?;
    let scene_name = str_arg(args, "scene")?;
    let path = project.new_scene(scene_name)?;
    if path.exists() {
        return Err(format!(
            "scene {scene_name:?} already exists; refusing to overwrite"
        ));
    }
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("scene")
        .to_string();
    let scene = Scene::new(name);
    project.create_scene_file(&path, &scene)?;
    Ok(json!({ "created": scene_name, "format": SCENE_FORMAT }).to_string())
}

fn entity_create(args: &Value) -> Result<String, String> {
    require_confirm(args)?;
    let project = Project::open(str_arg(args, "project")?)?;
    let (path, mut scene) = project.load_scene(str_arg(args, "scene")?)?;
    let name = str_arg(args, "name")?;
    if name.trim().is_empty() {
        return Err("entity name is empty".to_string());
    }
    let x = number_arg(args, "x")?.unwrap_or(0.0);
    let y = number_arg(args, "y")?.unwrap_or(0.0);
    let id = scene
        .entities
        .iter()
        .map(|entity| entity.id)
        .max()
        .unwrap_or(0)
        + 1;
    scene.entities.push(EntityRecord {
        id,
        name: name.to_string(),
        transform: Transform2D {
            position: Vec2::new(x, y),
            ..Transform2D::default()
        },
        sprite: None,
        script: None,
    });
    project.save_scene(&path, &scene)?;
    Ok(json!({ "entity_id": id, "entities": scene.entities.len() }).to_string())
}

fn entity_set_transform(args: &Value) -> Result<String, String> {
    require_confirm(args)?;
    let project = Project::open(str_arg(args, "project")?)?;
    let (path, mut scene) = project.load_scene(str_arg(args, "scene")?)?;
    let id = integer_arg(args, "entity_id")?;
    let entity = scene
        .entities
        .iter_mut()
        .find(|entity| entity.id == id)
        .ok_or_else(|| format!("entity {id} does not exist"))?;
    if let Some(x) = number_arg(args, "x")? {
        entity.transform.position.x = x;
    }
    if let Some(y) = number_arg(args, "y")? {
        entity.transform.position.y = y;
    }
    if let Some(rotation) = number_arg(args, "rotation")? {
        entity.transform.rotation = rotation;
    }
    if let Some(scale_x) = number_arg(args, "scale_x")? {
        entity.transform.scale.x = scale_x;
    }
    if let Some(scale_y) = number_arg(args, "scale_y")? {
        entity.transform.scale.y = scale_y;
    }
    let transform = entity.transform;
    project.save_scene(&path, &scene)?;
    Ok(json!({
        "entity_id": id,
        "transform": {
            "x": transform.position.x,
            "y": transform.position.y,
            "rotation": transform.rotation,
            "scale_x": transform.scale.x,
            "scale_y": transform.scale.y
        }
    })
    .to_string())
}

fn entity_delete(args: &Value) -> Result<String, String> {
    require_confirm(args)?;
    let project = Project::open(str_arg(args, "project")?)?;
    let (path, mut scene) = project.load_scene(str_arg(args, "scene")?)?;
    let id = integer_arg(args, "entity_id")?;
    let before = scene.entities.len();
    scene.entities.retain(|entity| entity.id != id);
    if scene.entities.len() == before {
        return Err(format!("entity {id} does not exist"));
    }
    project.save_scene(&path, &scene)?;
    Ok(json!({ "deleted": id, "entities": scene.entities.len() }).to_string())
}

fn require_confirm(args: &Value) -> Result<(), String> {
    match args.get("confirm") {
        Some(Value::Bool(true)) => Ok(()),
        _ => Err("confirmation_required: pass confirm=true to perform this write".to_string()),
    }
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument: {key}"))
}

fn number_arg(args: &Value, key: &str) -> Result<Option<f32>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => {
            let number = value
                .as_f64()
                .ok_or_else(|| format!("{key} must be a number"))? as f32;
            if number.is_finite() {
                Ok(Some(number))
            } else {
                Err(format!("{key} must be finite"))
            }
        }
    }
}

fn integer_arg(args: &Value, key: &str) -> Result<u64, String> {
    args.get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing integer argument: {key}"))
}
