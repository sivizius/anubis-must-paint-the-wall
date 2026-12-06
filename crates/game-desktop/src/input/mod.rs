//! Input from every device, combined into the core's [`Input`].
//!
//! The submodules hold what each device reports; the window's events and the
//! gamepads' polling feed them (`window.rs`, `devices.rs`). Everything here is
//! plain state, so it is tested without a window.

pub mod gamepad;
pub mod keyboard;
pub mod pointer;

use game_core::Input;

use self::gamepad::Gamepads;
use self::keyboard::Keyboard;
use self::pointer::Pointer;

/// Directions held on one device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Directions {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl Directions {
    /// The directions held on either.
    pub fn or(self, other: Self) -> Self {
        Self {
            left: self.left || other.left,
            right: self.right || other.right,
            up: self.up || other.up,
            down: self.down || other.down,
        }
    }
}

/// What every input device holds right now.
#[derive(Debug, Default)]
pub struct InputState {
    pub keyboard: Keyboard,
    /// Mouse button or finger held in the window.
    pub pointer: Pointer,
    pub gamepads: Gamepads,
}

impl InputState {
    /// All devices together, as the core's input.
    pub fn to_game_input(&self) -> Input {
        let directions = self.keyboard.directions().or(self.gamepads.directions());
        Input {
            left: directions.left,
            right: directions.right,
            up: directions.up,
            down: directions.down,
            action: self.keyboard.is_action_held() || self.gamepads.is_action_held(),
            pointer: self.pointer.position(),
        }
    }

    /// Releases the keys and the pointer, e.g. when the window loses focus, so nothing stays
    /// "held". Gamepads are polled, so they need no releasing.
    pub fn release_all(&mut self) {
        self.keyboard.release_all();
        self.pointer.release();
    }
}

#[cfg(test)]
mod tests {
    use winit::keyboard::KeyCode;

    use super::*;
    use crate::input::gamepad::{GamepadSnapshot, StandardButton};

    #[test]
    fn combines_all_devices() {
        let mut input = InputState::default();
        input.keyboard.press(KeyCode::KeyA);
        input.gamepads.update(&GamepadSnapshot {
            pressed: StandardButton::RightTrigger.mask() | StandardButton::DpadUp.mask(),
            stick: (0.0, 0.9),
        });
        let game_input = input.to_game_input();
        assert!(game_input.left && game_input.up && game_input.down && !game_input.right);
        assert!(game_input.action, "the right trigger paints");
        assert_eq!(game_input.pointer, None);
    }

    #[test]
    fn releasing_everything_keeps_nothing_held() {
        let mut input = InputState::default();
        input.keyboard.press(KeyCode::Space);
        input.keyboard.press(KeyCode::ArrowRight);
        input.pointer.hold(0, (300.0, 200.0));
        assert_eq!(input.to_game_input().pointer, Some((300.0, 200.0)));
        input.release_all();
        assert_eq!(input.to_game_input(), Input::default());
    }
}
