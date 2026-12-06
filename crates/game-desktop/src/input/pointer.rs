//! The mouse button or a finger held in the window: Anubis walks towards it
//! and paints. Only the most recent one is tracked, as in the browser.

/// The mouse's id; fingers have the ids the system gives them.
pub const MOUSE: u64 = u64::MAX;

/// The pointer held in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeldPointer {
    id: u64,
    position: (f64, f64),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    held: Option<HeldPointer>,
}

impl Pointer {
    /// Holds pointer `id` at `position` (view coordinates); it replaces any other.
    pub fn hold(&mut self, id: u64, position: (f64, f64)) {
        self.held = Some(HeldPointer { id, position });
    }

    /// Moves pointer `id`, if it is the one held.
    pub fn move_to(&mut self, id: u64, position: (f64, f64)) {
        if let Some(held) = self.held.as_mut().filter(|held| held.id == id) {
            held.position = position;
        }
    }

    /// Lets go of pointer `id`, if it is the one held.
    pub fn lift(&mut self, id: u64) {
        if self.held.is_some_and(|held| held.id == id) {
            self.held = None;
        }
    }

    pub fn release(&mut self) {
        self.held = None;
    }

    /// Where the pointer is held, in view coordinates.
    pub fn position(&self) -> Option<(f64, f64)> {
        self.held.map(|held| held.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_only_the_held_pointer() {
        let mut pointer = Pointer::default();
        pointer.move_to(MOUSE, (5.0, 5.0));
        assert_eq!(pointer.position(), None, "not held");
        pointer.hold(MOUSE, (10.0, 20.0));
        pointer.move_to(2, (30.0, 40.0));
        assert_eq!(pointer.position(), Some((10.0, 20.0)));
        pointer.move_to(MOUSE, (50.0, 60.0));
        assert_eq!(pointer.position(), Some((50.0, 60.0)));
        pointer.lift(2);
        assert!(pointer.position().is_some(), "another pointer lifted");
        pointer.lift(MOUSE);
        assert_eq!(pointer.position(), None);
    }

    #[test]
    fn the_most_recent_pointer_wins() {
        let mut pointer = Pointer::default();
        pointer.hold(1, (10.0, 20.0));
        pointer.hold(2, (30.0, 40.0));
        pointer.lift(1);
        assert_eq!(pointer.position(), Some((30.0, 40.0)));
        pointer.release();
        assert_eq!(pointer.position(), None);
    }
}
