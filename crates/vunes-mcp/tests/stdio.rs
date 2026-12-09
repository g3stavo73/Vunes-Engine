//! End-to-end tests for the MCP stdio server.

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use vunes_core::{ProjectConfig, Scene};

fn temp_project() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vunes-mcp-{}-{unique}", std::process::id()));
    fs::create_dir_all(dir.join("scenes")).unwrap();
    fs::write(
        dir.join("vunes.project.json"),
        ProjectConfig::default().to_json().unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("scenes/main.vscene"),
        Scene::new("main").to_json().unwrap(),
    )
    .unwrap();
    dir
}

fn request(project: &Path, method: &str, params: Value) -> Value {
    let payload = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let mut child = Command::new(env!("CARGO_BIN_EXE_vunes-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn vunes-mcp");
    {
        let mut stdin = child.stdin.take().unwrap();
        writeln!(stdin, "{payload}").unwrap();
    }
    let mut output = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    child.wait().unwrap();
    let line = output
        .lines()
        .find(|line| !line.trim().is_empty())
        .expect("server produced no response");
    let response: Value = serde_json::from_str(line).expect("response is JSON");
    let _ = project;
    response
}

fn tool(project: &Path, name: &str, arguments: Value) -> (String, bool) {
    let response = request(
        project,
        "tools/call",
        json!({ "name": name, "arguments": arguments }),
    );
    let result = &response["result"];
    (
        result["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        result["isError"].as_bool().unwrap_or(false),
    )
}

#[test]
fn initialize_reports_server_info() {
    let project = temp_project();
    let response = request(
        &project,
        "initialize",
        json!({ "protocolVersion": "2025-06-18" }),
    );
    assert_eq!(response["result"]["serverInfo"]["name"], "vunes-mcp");
    assert_eq!(response["result"]["protocolVersion"], "2025-06-18");
    fs::remove_dir_all(project).ok();
}

#[test]
fn tools_and_resources_are_listed() {
    let project = temp_project();
    let tools = request(&project, "tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"vunes_scene_read"));
    assert!(names.contains(&"vunes_entity_create"));

    let resources = request(&project, "resources/list", json!({}));
    assert_eq!(
        resources["result"]["resources"].as_array().unwrap().len(),
        3
    );
    fs::remove_dir_all(project).ok();
}

#[test]
fn project_info_and_scene_read() {
    let project = temp_project();
    let (text, is_error) = tool(
        &project,
        "vunes_project_info",
        json!({ "project": project }),
    );
    assert!(!is_error, "{text}");
    let info: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(info["name"], "Vunes Game");
    assert_eq!(info["main_scene"], "main.vscene");

    let (scene, is_error) = tool(
        &project,
        "vunes_scene_read",
        json!({ "project": project, "scene": "main.vscene" }),
    );
    assert!(!is_error, "{scene}");
    let scene: Value = serde_json::from_str(&scene).unwrap();
    assert_eq!(scene["format"], "vunes.scene/v1");

    let (validation, is_error) = tool(
        &project,
        "vunes_scene_validate",
        json!({ "project": project, "scene": "main.vscene" }),
    );
    assert!(!is_error);
    let validation: Value = serde_json::from_str(&validation).unwrap();
    assert_eq!(validation["valid"], true);
    fs::remove_dir_all(project).ok();
}

#[test]
fn writes_require_confirmation() {
    let project = temp_project();
    let (text, is_error) = tool(
        &project,
        "vunes_entity_create",
        json!({ "project": project, "scene": "main.vscene", "name": "Player" }),
    );
    assert!(is_error);
    assert!(text.contains("confirmation_required"));
    let scene = fs::read_to_string(project.join("scenes/main.vscene")).unwrap();
    assert!(!scene.contains("Player"));
    fs::remove_dir_all(project).ok();
}

#[test]
fn entity_create_and_transform_persist() {
    let project = temp_project();
    let (text, is_error) = tool(
        &project,
        "vunes_entity_create",
        json!({ "project": project, "scene": "main.vscene", "name": "Player", "x": 10.0, "y": 20.0, "confirm": true }),
    );
    assert!(!is_error, "{text}");
    let created: Value = serde_json::from_str(&text).unwrap();
    let id = created["entity_id"].as_u64().unwrap();

    let (text, is_error) = tool(
        &project,
        "vunes_entity_set_transform",
        json!({ "project": project, "scene": "main.vscene", "entity_id": id, "x": 5.0, "rotation": 0.5, "confirm": true }),
    );
    assert!(!is_error, "{text}");

    let scene = fs::read_to_string(project.join("scenes/main.vscene")).unwrap();
    let scene: Value = serde_json::from_str(&scene).unwrap();
    assert_eq!(scene["entities"][0]["name"], "Player");
    assert_eq!(scene["entities"][0]["transform"]["position"]["x"], 5.0);
    assert_eq!(scene["entities"][0]["transform"]["position"]["y"], 20.0);
    assert_eq!(scene["entities"][0]["transform"]["rotation"], 0.5);
    fs::remove_dir_all(project).ok();
}

#[test]
fn rejects_path_traversal() {
    let project = temp_project();
    let (text, is_error) = tool(
        &project,
        "vunes_scene_read",
        json!({ "project": project, "scene": "../vunes.project.json" }),
    );
    assert!(is_error);
    assert!(text.contains("must end with .vscene") || text.contains("unsafe"));
    fs::remove_dir_all(project).ok();
}

#[test]
fn rejects_non_numeric_transform_values() {
    let project = temp_project();
    let (text, is_error) = tool(
        &project,
        "vunes_entity_create",
        json!({ "project": project, "scene": "main.vscene", "name": "Player", "x": "left", "confirm": true }),
    );
    assert!(is_error);
    assert!(text.contains("x must be a number"));
    fs::remove_dir_all(project).ok();
}

#[test]
fn resources_expose_format_docs() {
    let project = temp_project();
    let response = request(
        &project,
        "resources/read",
        json!({ "uri": "vunes://schema/scene" }),
    );
    let text = response["result"]["contents"][0]["text"].as_str().unwrap();
    assert!(text.contains("vunes.scene/v1"));
    fs::remove_dir_all(project).ok();
}
