//! Keyboard/mouse state and named action bindings.

use crate::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Space,
    Escape,
    Enter,
    Tab,
    Shift,
    Control,
    Alt,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
}

#[derive(Debug, Clone, Default)]
pub struct InputState {
    down: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    released: HashSet<KeyCode>,
    mouse_position: Vec2,
    mouse_buttons: HashSet<u8>,
    actions: HashMap<String, Vec<KeyCode>>,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn press(&mut self, key: KeyCode) {
        if self.down.insert(key) {
            self.pressed.insert(key);
        }
    }

    pub fn release(&mut self, key: KeyCode) {
        if self.down.remove(&key) {
            self.released.insert(key);
        }
    }

    /// Clears per-frame edges. Call once at the end of each frame.
    pub fn begin_frame(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }

    pub fn is_down(&self, key: KeyCode) -> bool {
        self.down.contains(&key)
    }

    pub fn was_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key)
    }

    pub fn was_released(&self, key: KeyCode) -> bool {
        self.released.contains(&key)
    }

    pub fn bind_action(
        &mut self,
        action: impl Into<String>,
        keys: impl IntoIterator<Item = KeyCode>,
    ) {
        self.actions
            .insert(action.into(), keys.into_iter().collect());
    }

    pub fn is_action_down(&self, action: &str) -> bool {
        self.actions
            .get(action)
            .map(|keys| keys.iter().any(|key| self.down.contains(key)))
            .unwrap_or(false)
    }

    pub fn set_mouse_position(&mut self, position: Vec2) {
        if position.is_finite() {
            self.mouse_position = position;
        }
    }

    pub fn mouse_position(&self) -> Vec2 {
        self.mouse_position
    }

    pub fn set_mouse_button(&mut self, button: u8, down: bool) {
        if down {
            self.mouse_buttons.insert(button);
        } else {
            self.mouse_buttons.remove(&button);
        }
    }

    pub fn is_mouse_button_down(&self, button: u8) -> bool {
        self.mouse_buttons.contains(&button)
    }

    pub fn clear(&mut self) {
        self.down.clear();
        self.pressed.clear();
        self.released.clear();
        self.mouse_buttons.clear();
        self.mouse_position = Vec2::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_release_track_edges() {
        let mut input = InputState::new();
        input.press(KeyCode::Space);
        assert!(input.is_down(KeyCode::Space));
        assert!(input.was_pressed(KeyCode::Space));
        input.begin_frame();
        assert!(!input.was_pressed(KeyCode::Space));
        assert!(input.is_down(KeyCode::Space));
        input.release(KeyCode::Space);
        assert!(input.was_released(KeyCode::Space));
        assert!(!input.is_down(KeyCode::Space));
    }

    #[test]
    fn actions_match_any_bound_key() {
        let mut input = InputState::new();
        input.bind_action("jump", [KeyCode::Space, KeyCode::W]);
        input.press(KeyCode::W);
        assert!(input.is_action_down("jump"));
        assert!(!input.is_action_down("fire"));
    }

    #[test]
    fn ignores_non_finite_mouse_positions() {
        let mut input = InputState::new();
        input.set_mouse_position(Vec2::new(3.0, 4.0));
        input.set_mouse_position(Vec2::new(f32::INFINITY, 0.0));
        assert_eq!(input.mouse_position(), Vec2::new(3.0, 4.0));
    }
}
