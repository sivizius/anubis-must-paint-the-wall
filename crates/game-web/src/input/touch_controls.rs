//! The on-screen controls of touch devices: the action button ("Paint / Move
//! Ladder") and the d-pad. The d-pad's direction follows the finger while it
//! slides around; holding it between two arrows gives a diagonal.

use super::Directions;

/// The middle of the d-pad that does nothing, as a fraction of its width.
const DPAD_DEAD_ZONE: f64 = 0.15;
/// A direction counts if it is at least this fraction of the other axis (roughly equal: diagonal).
const DPAD_DIAGONAL_RATIO: f64 = 0.5;

/// The directions held at offset (`dx`, `dy`) from the centre of a d-pad `width` pixels wide.
pub fn dpad_directions(dx: f64, dy: f64, width: f64) -> Directions {
    let dead_zone = width * DPAD_DEAD_ZONE;
    // A direction counts if it dominates or roughly equals the other axis.
    let horizontal = dx.abs() > dead_zone && dx.abs() >= dy.abs() * DPAD_DIAGONAL_RATIO;
    let vertical = dy.abs() > dead_zone && dy.abs() >= dx.abs() * DPAD_DIAGONAL_RATIO;
    Directions {
        left: horizontal && dx < 0.0,
        right: horizontal && dx > 0.0,
        up: vertical && dy < 0.0,
        down: vertical && dy > 0.0,
    }
}

/// What is held on the on-screen controls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchControls {
    button_held: bool,
    /// The finger on the d-pad, by pointer id.
    dpad_pointer: Option<i32>,
    dpad: Directions,
}

impl TouchControls {
    pub fn press_button(&mut self) {
        self.button_held = true;
    }

    pub fn release_button(&mut self) {
        self.button_held = false;
    }

    pub fn is_button_held(&self) -> bool {
        self.button_held
    }

    /// Pointer `id` touched the d-pad and holds `directions`.
    pub fn touch_dpad(&mut self, id: i32, directions: Directions) {
        self.dpad_pointer = Some(id);
        self.dpad = directions;
    }

    /// Whether pointer `id` is the finger on the d-pad.
    pub fn is_dpad_pointer(&self, id: i32) -> bool {
        self.dpad_pointer == Some(id)
    }

    pub fn release_dpad(&mut self) {
        self.dpad_pointer = None;
        self.dpad = Directions::default();
    }

    pub fn directions(&self) -> Directions {
        self.dpad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: f64 = 132.0;

    #[test]
    fn the_middle_does_nothing() {
        assert_eq!(dpad_directions(19.0, -19.0, WIDTH), Directions::default());
    }

    #[test]
    fn straight_directions() {
        let right = dpad_directions(50.0, 10.0, WIDTH);
        assert!(right.right && !right.up && !right.down && !right.left);
        let up = dpad_directions(-20.0, -50.0, WIDTH);
        assert!(up.up && !up.left && !up.right && !up.down);
    }

    #[test]
    fn diagonals_between_two_arrows() {
        let down_left = dpad_directions(-40.0, 45.0, WIDTH);
        assert!(down_left.down && down_left.left && !down_left.up && !down_left.right);
        // Exactly half the other axis still counts.
        let up_right = dpad_directions(50.0, -25.0, WIDTH);
        assert!(up_right.up && up_right.right);
    }

    #[test]
    fn tracks_one_finger_on_the_dpad() {
        let mut touch = TouchControls::default();
        let left = dpad_directions(-50.0, 0.0, WIDTH);
        touch.touch_dpad(3, left);
        assert!(touch.is_dpad_pointer(3) && !touch.is_dpad_pointer(4));
        assert_eq!(touch.directions(), left);
        touch.release_dpad();
        assert!(!touch.is_dpad_pointer(3));
        assert_eq!(touch.directions(), Directions::default());
    }
}
