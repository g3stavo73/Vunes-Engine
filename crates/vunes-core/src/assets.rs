//! Asset identity and path validation.

use crate::error::ProjectError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AssetId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    Texture,
    Audio,
    Scene,
    Script,
    Other,
}

/// A relative, normalized asset path. Rejects absolute paths, `..`, and
/// backslashes so the same project works on every supported platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetPath(String);

impl AssetPath {
    pub fn new(path: impl Into<String>) -> Result<Self, ProjectError> {
        let path = path.into();
        let trimmed = path.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('/')
            || trimmed.contains('\\')
            || trimmed.contains(':')
            || trimmed
                .split('/')
                .any(|segment| segment.is_empty() || segment == "." || segment == "..")
        {
            return Err(ProjectError::UnsafePath(path));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Default)]
pub struct AssetRegistry {
    next: u64,
    by_path: HashMap<String, AssetId>,
    by_id: HashMap<AssetId, AssetKind>,
}

impl AssetRegistry {
    pub fn new() -> Self {
        Self {
            next: 1,
            ..Self::default()
        }
    }

    /// Registers a path once and returns the same id on later calls.
    pub fn register(&mut self, path: &AssetPath, kind: AssetKind) -> AssetId {
        if let Some(id) = self.by_path.get(path.as_str()) {
            return *id;
        }
        let id = AssetId(self.next);
        self.next += 1;
        self.by_path.insert(path.as_str().to_string(), id);
        self.by_id.insert(id, kind);
        id
    }

    pub fn kind(&self, id: AssetId) -> Option<AssetKind> {
        self.by_id.get(&id).copied()
    }

    pub fn id_for(&self, path: &AssetPath) -> Option<AssetId> {
        self.by_path.get(path.as_str()).copied()
    }

    pub fn len(&self) -> usize {
        self.by_path.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_path.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_paths() {
        for bad in ["", "/abs", "../up", "a/../b", "a\\b", "C:/x", "a//b", "./a"] {
            assert!(
                AssetPath::new(bad).is_err(),
                "expected {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn accepts_relative_paths() {
        assert_eq!(
            AssetPath::new("textures/player.png").unwrap().as_str(),
            "textures/player.png"
        );
    }

    #[test]
    fn registry_is_idempotent_per_path() {
        let mut registry = AssetRegistry::new();
        let path = AssetPath::new("audio/jump.wav").unwrap();
        let first = registry.register(&path, AssetKind::Audio);
        let second = registry.register(&path, AssetKind::Audio);
        assert_eq!(first, second);
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.kind(first), Some(AssetKind::Audio));
    }
}
