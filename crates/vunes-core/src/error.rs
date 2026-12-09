//! Error types shared by the core, the FFI layer and tooling.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneError {
    #[error("scene JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported scene format: {0}")]
    UnsupportedFormat(String),
    #[error("duplicate entity id: {0}")]
    DuplicateId(u64),
    #[error("entity {0} has a non-finite transform")]
    InvalidTransform(u64),
    #[error("entity {0} has an empty name")]
    EmptyName(u64),
    #[error("entity {0} has an empty sprite texture and size")]
    InvalidSprite(u64),
}

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("project JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported project format: {0}")]
    UnsupportedFormat(String),
    #[error("project name is empty")]
    EmptyName,
    #[error("unsafe relative path: {0}")]
    UnsafePath(String),
    #[error("main scene must end with .vscene: {0}")]
    InvalidMainScene(String),
}
