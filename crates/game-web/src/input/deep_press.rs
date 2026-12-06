//! Deep presses: pressing hard with a pen or a finger on a pressure-sensitive
//! screen, for the game's secrets. Force Touch trackpads (Safari on macOS)
//! report a deep press with an event of its own; pens (`PointerEvent.pressure`)
//! and screens (`Touch.force`) report a force from 0 to 1, which is followed here.
//!
//! A press counts as deep when its force rises to [`DEEP_PRESS_FORCE`] after it
//! began lighter. So devices that report the same force for every touch (some
//! report 1 throughout) never trigger it, and one press triggers it once.

/// The force from which a press counts as deep, from 0 to 1.
pub const DEEP_PRESS_FORCE: f64 = 0.75;

/// The presses of one kind of device (pens or touches) that may still become deep.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeepPresses {
    /// Ids of presses that began lightly and were not deep yet.
    light: Vec<i32>,
}

impl DeepPresses {
    /// Press `id` began with `force`.
    pub fn begin(&mut self, id: i32, force: f64) {
        self.end(id);
        if force < DEEP_PRESS_FORCE {
            self.light.push(id);
        }
    }

    /// The force of press `id` changed; returns whether it just became a deep press.
    pub fn change(&mut self, id: i32, force: f64) -> bool {
        let Some(index) = self.light.iter().position(|&light| light == id) else {
            return false;
        };
        let deep = force >= DEEP_PRESS_FORCE;
        if deep {
            self.light.swap_remove(index);
        }
        deep
    }

    /// Press `id` ended.
    pub fn end(&mut self, id: i32) {
        self.light.retain(|&light| light != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_that_gets_harder_is_deep_once() {
        let mut presses = DeepPresses::default();
        presses.begin(1, 0.2);
        assert!(!presses.change(1, 0.5));
        assert!(presses.change(1, 0.9));
        assert!(!presses.change(1, 1.0), "only once per press");
        presses.end(1);
        presses.begin(1, 0.1);
        assert!(presses.change(1, 0.8), "the next press");
    }

    #[test]
    fn a_press_that_starts_hard_is_not_deep() {
        let mut presses = DeepPresses::default();
        presses.begin(7, 1.0);
        assert!(!presses.change(7, 1.0), "the same force for every touch");
    }

    #[test]
    fn presses_are_told_apart() {
        let mut presses = DeepPresses::default();
        presses.begin(1, 0.1);
        presses.begin(2, 0.1);
        presses.end(1);
        assert!(!presses.change(1, 0.9), "ended");
        assert!(presses.change(2, 0.9));
        assert!(!presses.change(3, 0.9), "never began");
    }
}
