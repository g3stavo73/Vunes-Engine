//! `vunes.project.json` model.

use crate::assets::AssetPath;
use crate::error::ProjectError;
use serde::{Deserialize, Serialize};

pub const PROJECT_FORMAT: &str = "vunes.project/v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub format: String,
    pub name: String,
    pub version: String,
    pub scenes_dir: String,
    pub scripts_dir: String,
    pub main_scene: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            format: PROJECT_FORMAT.to_string(),
            name: "Vunes Game".to_string(),
            version: "0.1.0".to_string(),
            scenes_dir: "scenes".to_string(),
            scripts_dir: "scripts".to_string(),
            main_scene: "main.vscene".to_string(),
        }
    }
}

impl ProjectConfig {
    pub fn from_json(json: &str) -> Result<Self, ProjectError> {
        let config: ProjectConfig = serde_json::from_str(json)?;
        config.validate()?;
        Ok(config)
    }

    pub fn to_json(&self) -> Result<String, ProjectError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn validate(&self) -> Result<(), ProjectError> {
        if self.format != PROJECT_FORMAT {
            return Err(ProjectError::UnsupportedFormat(self.format.clone()));
        }
        if self.name.trim().is_empty() {
            return Err(ProjectError::EmptyName);
        }
        AssetPath::new(self.scenes_dir.clone())?;
        AssetPath::new(self.scripts_dir.clone())?;
        AssetPath::new(self.main_scene.clone())?;
        if !self.main_scene.ends_with(".vscene") {
            return Err(ProjectError::InvalidMainScene(self.main_scene.clone()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        ProjectConfig::default().validate().unwrap();
    }

    #[test]
    fn rejects_bad_format_and_main_scene() {
        let config = ProjectConfig {
            format: "vunes.project/v0".into(),
            ..ProjectConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ProjectError::UnsupportedFormat(_))
        ));

        let config = ProjectConfig {
            main_scene: "main.json".into(),
            ..ProjectConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ProjectError::InvalidMainScene(_))
        ));
    }

    #[test]
    fn rejects_unsafe_directories() {
        let config = ProjectConfig {
            scenes_dir: "../scenes".into(),
            ..ProjectConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ProjectError::UnsafePath(_))
        ));
    }

    #[test]
    fn json_round_trip() {
        let config = ProjectConfig::default();
        let parsed = ProjectConfig::from_json(&config.to_json().unwrap()).unwrap();
        assert_eq!(parsed, config);
    }
}
