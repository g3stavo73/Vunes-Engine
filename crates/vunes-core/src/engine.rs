//! Engine facade used by the player, the editor and the C ABI.

use crate::components::{Script, Sprite, Transform2D};
use crate::error::SceneError;
use crate::input::InputState;
use crate::project::ProjectConfig;
use crate::scene::{Scene, SCENE_FORMAT};
use crate::time::{FixedTimestep, Time};
use crate::world::World;

pub struct Engine {
    world: World,
    time: Time,
    fixed: FixedTimestep,
    input: InputState,
    project: Option<ProjectConfig>,
    last_error: Option<String>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            time: Time::new(),
            fixed: FixedTimestep::new(1.0 / 60.0),
            input: InputState::new(),
            project: None,
            last_error: None,
        }
    }

    pub fn with_fixed_step(mut self, step: f32) -> Self {
        self.fixed = FixedTimestep::new(step);
        self
    }

    /// Advances time and returns how many fixed steps should run.
    /// Per-frame input edges are cleared at the end of the tick.
    pub fn tick(&mut self, delta: f32) -> u32 {
        self.time.advance(delta);
        let steps = self.fixed.advance(delta);
        self.input.begin_frame();
        steps
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn time(&self) -> &Time {
        &self.time
    }

    pub fn input(&self) -> &InputState {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut InputState {
        &mut self.input
    }

    pub fn project(&self) -> Option<&ProjectConfig> {
        self.project.as_ref()
    }

    pub fn set_project(&mut self, project: ProjectConfig) {
        self.project = Some(project);
    }

    pub fn spawn(&mut self, name: impl Into<String>) -> u64 {
        self.world.spawn(name)
    }

    pub fn despawn(&mut self, id: u64) -> bool {
        self.world.despawn(id)
    }

    pub fn set_transform(&mut self, id: u64, transform: Transform2D) -> bool {
        self.world.set_transform(id, transform)
    }

    pub fn set_sprite(&mut self, id: u64, sprite: Option<Sprite>) -> bool {
        self.world.set_sprite(id, sprite)
    }

    pub fn set_script(&mut self, id: u64, script: Option<Script>) -> bool {
        self.world.set_script(id, script)
    }

    pub fn load_scene_json(&mut self, json: &str) -> Result<(), SceneError> {
        match Scene::from_json(json) {
            Ok(scene) => {
                self.world.load_records(&scene.entities);
                self.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                Err(error)
            }
        }
    }

    pub fn scene_json(&self, name: impl Into<String>) -> Result<String, SceneError> {
        let scene = Scene {
            format: SCENE_FORMAT.to_string(),
            name: name.into(),
            entities: self.world.records(),
        };
        scene.validate()?;
        scene.to_json()
    }

    pub fn set_last_error(&mut self, message: impl Into<String>) {
        self.last_error = Some(message.into());
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn clear_error(&mut self) {
        self.last_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec2;

    #[test]
    fn tick_produces_fixed_steps() {
        let mut engine = Engine::new();
        assert_eq!(engine.tick(1.0 / 60.0), 1);
        assert_eq!(engine.time().frame(), 1);
        assert_eq!(engine.tick(0.0), 0);
    }

    #[test]
    fn scene_round_trip_through_engine() {
        let mut engine = Engine::new();
        let id = engine.spawn("Player");
        engine.set_transform(
            id,
            Transform2D {
                position: Vec2::new(8.0, 9.0),
                ..Transform2D::default()
            },
        );
        let json = engine.scene_json("main").unwrap();
        assert!(json.contains("Player"));

        let mut other = Engine::new();
        other.load_scene_json(&json).unwrap();
        assert_eq!(other.world().len(), 1);
        assert_eq!(
            other.world().transform(id).unwrap().position,
            Vec2::new(8.0, 9.0)
        );
    }

    #[test]
    fn invalid_scene_sets_last_error() {
        let mut engine = Engine::new();
        let error = engine.load_scene_json("{\"format\":\"wrong\"}");
        assert!(error.is_err());
        assert!(engine.last_error().is_some());
    }
}
