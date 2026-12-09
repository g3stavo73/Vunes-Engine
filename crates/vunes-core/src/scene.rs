//! Scene documents (`.vscene`) and their validation rules.

use crate::components::{Script, Sprite, Transform2D};
use crate::error::SceneError;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SCENE_FORMAT: &str = "vunes.scene/v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityRecord {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub transform: Transform2D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite: Option<Sprite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<Script>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub format: String,
    pub name: String,
    #[serde(default)]
    pub entities: Vec<EntityRecord>,
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            format: SCENE_FORMAT.to_string(),
            name: name.into(),
            entities: Vec::new(),
        }
    }

    pub fn from_json(json: &str) -> Result<Self, SceneError> {
        let scene: Scene = serde_json::from_str(json)?;
        scene.validate()?;
        Ok(scene)
    }

    pub fn to_json(&self) -> Result<String, SceneError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn validate(&self) -> Result<(), SceneError> {
        if self.format != SCENE_FORMAT {
            return Err(SceneError::UnsupportedFormat(self.format.clone()));
        }
        let mut seen = HashSet::new();
        for entity in &self.entities {
            if !seen.insert(entity.id) {
                return Err(SceneError::DuplicateId(entity.id));
            }
            if entity.name.trim().is_empty() {
                return Err(SceneError::EmptyName(entity.id));
            }
            if !entity.transform.is_finite() {
                return Err(SceneError::InvalidTransform(entity.id));
            }
            if let Some(sprite) = &entity.sprite {
                let size = sprite.size;
                if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 || !sprite.color.is_finite()
                {
                    return Err(SceneError::InvalidSprite(entity.id));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec2;

    #[test]
    fn new_scene_has_expected_format() {
        let scene = Scene::new("main");
        assert_eq!(scene.format, SCENE_FORMAT);
        assert_eq!(scene.name, "main");
        assert!(scene.entities.is_empty());
    }

    #[test]
    fn rejects_unknown_format() {
        let scene = Scene {
            format: "vunes.scene/v0".into(),
            name: "main".into(),
            entities: vec![],
        };
        assert!(matches!(
            scene.validate(),
            Err(SceneError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn rejects_duplicate_ids() {
        let record = EntityRecord {
            id: 1,
            name: "A".into(),
            transform: Transform2D::default(),
            sprite: None,
            script: None,
        };
        let scene = Scene {
            format: SCENE_FORMAT.into(),
            name: "main".into(),
            entities: vec![record.clone(), record],
        };
        assert!(matches!(scene.validate(), Err(SceneError::DuplicateId(1))));
    }

    #[test]
    fn rejects_non_finite_transform() {
        let scene = Scene {
            format: SCENE_FORMAT.into(),
            name: "main".into(),
            entities: vec![EntityRecord {
                id: 7,
                name: "Bad".into(),
                transform: Transform2D {
                    position: Vec2::new(f32::NAN, 0.0),
                    ..Transform2D::default()
                },
                sprite: None,
                script: None,
            }],
        };
        assert!(matches!(
            scene.validate(),
            Err(SceneError::InvalidTransform(7))
        ));
    }

    #[test]
    fn rejects_non_positive_sprite_size() {
        let sprite = Sprite {
            size: Vec2::new(0.0, 10.0),
            ..Sprite::default()
        };
        let scene = Scene {
            format: SCENE_FORMAT.into(),
            name: "main".into(),
            entities: vec![EntityRecord {
                id: 3,
                name: "Bad".into(),
                transform: Transform2D::default(),
                sprite: Some(sprite),
                script: None,
            }],
        };
        assert!(matches!(
            scene.validate(),
            Err(SceneError::InvalidSprite(3))
        ));
    }

    #[test]
    fn json_round_trip_preserves_entities() {
        let scene = Scene {
            format: SCENE_FORMAT.into(),
            name: "level1".into(),
            entities: vec![EntityRecord {
                id: 1,
                name: "Player".into(),
                transform: Transform2D {
                    position: Vec2::new(10.0, 20.0),
                    ..Transform2D::default()
                },
                sprite: Some(Sprite::default()),
                script: Some(Script {
                    assembly: "Game.dll".into(),
                    type_name: "Game.Player".into(),
                }),
            }],
        };
        let json = scene.to_json().unwrap();
        let parsed = Scene::from_json(&json).unwrap();
        assert_eq!(parsed, scene);
    }
}
