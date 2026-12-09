//! Built-in components available to every Vunes scene.

use crate::math::{Color, Vec2};
use serde::{Deserialize, Serialize};

/// Stable identifier owned by the engine, independent of storage details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transform2D {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }
}

impl Transform2D {
    pub fn is_finite(self) -> bool {
        self.position.is_finite() && self.rotation.is_finite() && self.scale.is_finite()
    }
}

/// A textured quad. Texture loading lands in a later milestone; the renderer
/// currently draws the tinted quad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sprite {
    pub texture: String,
    pub size: Vec2,
    pub layer: i32,
    pub color: Color,
    pub visible: bool,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            texture: String::new(),
            size: Vec2::new(32.0, 32.0),
            layer: 0,
            color: Color::WHITE,
            visible: true,
        }
    }
}

/// Reference to a C# behaviour type in a game assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    pub assembly: String,
    pub type_name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_defaults_are_identity() {
        let transform = Transform2D::default();
        assert_eq!(transform.position, Vec2::ZERO);
        assert_eq!(transform.rotation, 0.0);
        assert_eq!(transform.scale, Vec2::ONE);
        assert!(transform.is_finite());
    }

    #[test]
    fn transform_deserializes_missing_fields() {
        let transform: Transform2D =
            serde_json::from_str(r#"{ "position": { "x": 2.0, "y": 3.0 } }"#).unwrap();
        assert_eq!(transform.position, Vec2::new(2.0, 3.0));
        assert_eq!(transform.scale, Vec2::ONE);
    }
}
