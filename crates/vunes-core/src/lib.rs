//! Vunes Engine core.
//!
//! This crate has no platform or graphics dependencies so it can be tested
//! headless and reused by the FFI layer, the MCP server and tooling.

pub mod assets;
pub mod components;
pub mod engine;
pub mod error;
pub mod input;
pub mod math;
pub mod project;
pub mod scene;
pub mod time;
pub mod world;

pub use assets::{AssetId, AssetKind, AssetPath, AssetRegistry};
pub use components::{EntityId, Name, Script, Sprite, Transform2D};
pub use engine::Engine;
pub use error::{ProjectError, SceneError};
pub use input::{InputState, KeyCode};
pub use math::{Color, Vec2};
pub use project::{ProjectConfig, PROJECT_FORMAT};
pub use scene::{EntityRecord, Scene, SCENE_FORMAT};
pub use time::{FixedTimestep, Time};
pub use world::World;

/// Engine version reported by tooling and the C ABI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
