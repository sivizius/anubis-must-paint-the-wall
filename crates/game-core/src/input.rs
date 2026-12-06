//! Input: what the browser (or a desktop window) reads, and the controls the
//! game derives from it each step (`readControls` in the JavaScript version).

use crate::layout::FLOOR_Y;
use crate::world::Player;

/// What the player holds down right now, from any device.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    /// Paint, or grab the ladder: a key, the touch button or a gamepad button.
    pub action: bool,
    /// Pointer held on the canvas, in view coordinates (Anubis walks towards it).
    /// A held pointer also counts as action.
    pub pointer: Option<(f64, f64)>,
}

/// The pointer has to be this far to the side of Anubis to make him walk.
const POINTER_DEAD_ZONE_X: f64 = 14.0;
/// …and this far above or below his middle to make him climb.
const POINTER_DEAD_ZONE_Y: f64 = 30.0;
/// Height of Anubis' middle above his feet, which the pointer is compared with.
const PLAYER_MIDDLE_HEIGHT: f64 = 30.0;

/// The controls of one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Controls {
    pub action: bool,
    /// Action held now, but not in the previous step.
    pub action_pressed: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl Controls {
    /// Combines the input into controls; `was_acting` carries the action state between steps.
    pub fn read(input: &Input, was_acting: &mut bool, player: &Player) -> Self {
        let action = input.action || input.pointer.is_some();
        let action_pressed = action && !*was_acting;
        *was_acting = action;

        let mut controls = Self {
            action,
            action_pressed,
            left: input.left,
            right: input.right,
            up: input.up,
            down: input.down,
        };
        // While the pointer is held, Anubis moves towards it.
        if let Some((x, y)) = input.pointer {
            let dx = x - player.x;
            let dy = y - (FLOOR_Y - player.climb_height - PLAYER_MIDDLE_HEIGHT);
            controls.left |= dx < -POINTER_DEAD_ZONE_X;
            controls.right |= dx > POINTER_DEAD_ZONE_X;
            controls.up |= dy < -POINTER_DEAD_ZONE_Y;
            controls.down |= dy > POINTER_DEAD_ZONE_Y;
        }
        controls
    }

    pub fn is_moving(&self) -> bool {
        self.left || self.right || self.up || self.down
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_the_moment_action_is_pressed() {
        let player = Player::new();
        let mut was_acting = false;
        let held = Input {
            action: true,
            ..Input::default()
        };
        assert!(Controls::read(&held, &mut was_acting, &player).action_pressed);
        let again = Controls::read(&held, &mut was_acting, &player);
        assert!(again.action && !again.action_pressed);
        Controls::read(&Input::default(), &mut was_acting, &player);
        assert!(Controls::read(&held, &mut was_acting, &player).action_pressed);
    }

    #[test]
    fn walks_towards_a_held_pointer() {
        let player = Player::new(); // at x = 150, middle at y = 360
        let mut was_acting = false;
        let towards = |x, y, was_acting: &mut bool| {
            let input = Input {
                pointer: Some((x, y)),
                ..Input::default()
            };
            Controls::read(&input, was_acting, &player)
        };
        let controls = towards(300.0, 100.0, &mut was_acting);
        assert!(controls.action, "a held pointer paints");
        assert!(controls.right && controls.up && !controls.left && !controls.down);
        let controls = towards(140.0, 380.0, &mut was_acting);
        assert!(!controls.is_moving(), "inside the dead zone");
        let controls = towards(100.0, 400.0, &mut was_acting);
        assert!(controls.left && controls.down);
    }
}
