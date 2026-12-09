//! Safe access to a Vunes project directory.

use std::fs;
use std::path::{Path, PathBuf};
use vunes_core::{AssetPath, ProjectConfig, Scene};

pub const PROJECT_FILE: &str = "vunes.project.json";
pub const MAX_SCENE_BYTES: u64 = 2 * 1024 * 1024;

pub struct Project {
    root: PathBuf,
    config: ProjectConfig,
}

impl Project {
    pub fn open(path: &str) -> Result<Self, String> {
        if path.trim().is_empty() {
            return Err("project path is empty".to_string());
        }
        let root = fs::canonicalize(path)
            .map_err(|error| format!("cannot open project {path:?}: {error}"))?;
        if !root.is_dir() {
            return Err(format!("project path {path:?} is not a directory"));
        }
        let config_path = root.join(PROJECT_FILE);
        let json = fs::read_to_string(&config_path)
            .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
        let config = ProjectConfig::from_json(&json).map_err(|error| error.to_string())?;
        Ok(Self { root, config })
    }

    pub fn config(&self) -> &ProjectConfig {
        &self.config
    }

    pub fn scenes_dir(&self) -> PathBuf {
        self.root.join(&self.config.scenes_dir)
    }

    /// Resolves an existing scene file, rejecting paths that escape the scenes directory.
    pub fn existing_scene(&self, scene: &str) -> Result<PathBuf, String> {
        let candidate = self.scene_path(scene)?;
        let canonical = fs::canonicalize(&candidate)
            .map_err(|error| format!("scene {scene:?} not found: {error}"))?;
        let scenes_root = fs::canonicalize(self.scenes_dir())
            .map_err(|error| format!("scenes directory is missing: {error}"))?;
        if !canonical.starts_with(&scenes_root) {
            return Err(format!("scene {scene:?} escapes the scenes directory"));
        }
        Ok(canonical)
    }

    /// Resolves a scene path for creation. The scenes directory must exist.
    pub fn new_scene(&self, scene: &str) -> Result<PathBuf, String> {
        let candidate = self.scene_path(scene)?;
        let scenes_root = fs::canonicalize(self.scenes_dir())
            .map_err(|error| format!("scenes directory is missing: {error}"))?;
        let parent = candidate
            .parent()
            .ok_or_else(|| format!("invalid scene path {scene:?}"))?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create scenes directory: {error}"))?;
        let parent = fs::canonicalize(parent)
            .map_err(|error| format!("cannot resolve scene directory: {error}"))?;
        if !parent.starts_with(&scenes_root) {
            return Err(format!("scene {scene:?} escapes the scenes directory"));
        }
        Ok(candidate)
    }

    pub fn load_scene(&self, scene: &str) -> Result<(PathBuf, Scene), String> {
        let path = self.existing_scene(scene)?;
        let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;
        if metadata.len() > MAX_SCENE_BYTES {
            return Err(format!(
                "scene {scene:?} exceeds the {} byte limit",
                MAX_SCENE_BYTES
            ));
        }
        let json = fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let scene = Scene::from_json(&json).map_err(|error| error.to_string())?;
        Ok((path, scene))
    }

    /// Creates a new scene file without ever overwriting an existing one.
    pub fn create_scene_file(&self, path: &Path, scene: &Scene) -> Result<(), String> {
        scene.validate().map_err(|error| error.to_string())?;
        let json = scene.to_json().map_err(|error| error.to_string())?;
        let tmp = path.with_extension(format!("vscene.{}.tmp", std::process::id()));
        fs::write(&tmp, json)
            .map_err(|error| format!("cannot write {}: {error}", tmp.display()))?;
        let result = fs::hard_link(&tmp, path)
            .map_err(|error| format!("cannot create {}: {error}", path.display()));
        let _ = fs::remove_file(&tmp);
        result
    }

    pub fn save_scene(&self, path: &Path, scene: &Scene) -> Result<(), String> {
        scene.validate().map_err(|error| error.to_string())?;
        let json = scene.to_json().map_err(|error| error.to_string())?;
        write_atomic(path, &json)
    }

    pub fn list_scenes(&self) -> Result<Vec<(String, u64)>, String> {
        let dir = self.scenes_dir();
        let entries = fs::read_dir(&dir).map_err(|error| format!("cannot list scenes: {error}"))?;
        let mut scenes = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("vscene") {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default()
                    .to_string();
                let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
                scenes.push((name, size));
            }
        }
        scenes.sort();
        Ok(scenes)
    }

    fn scene_path(&self, scene: &str) -> Result<PathBuf, String> {
        let asset = AssetPath::new(scene).map_err(|error| error.to_string())?;
        if !asset.as_str().ends_with(".vscene") {
            return Err(format!("scene {scene:?} must end with .vscene"));
        }
        Ok(self.scenes_dir().join(asset.as_str()))
    }
}

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = path.with_extension(format!("vscene.{}.tmp", std::process::id()));
    fs::write(&tmp, contents)
        .map_err(|error| format!("cannot write {}: {error}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|error| format!("cannot replace {}: {error}", path.display()))
}
