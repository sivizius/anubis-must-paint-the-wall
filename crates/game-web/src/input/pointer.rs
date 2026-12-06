//! A mouse or finger held on the canvas: Anubis walks towards it and paints.
//! Only the most recent one is tracked.

use game_render::Viewport;

/// A rectangle in CSS pixels, like `getBoundingClientRect`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClientRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// Converts a position in CSS pixels (`clientX`, `clientY`) to view coordinates, for a canvas
/// shown at `rect` with `canvas_width` × `canvas_height` pixels.
pub fn client_to_view(
    client: (f64, f64),
    rect: &ClientRect,
    canvas_width: f64,
    canvas_height: f64,
    viewport: &Viewport,
) -> (f64, f64) {
    let canvas_x = (client.0 - rect.left) * canvas_width / rect.width;
    let canvas_y = (client.1 - rect.top) * canvas_height / rect.height;
    viewport.to_view(canvas_x, canvas_y)
}

/// The pointer held on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeldPointer {
    id: i32,
    position: (f64, f64),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    held: Option<HeldPointer>,
}

impl Pointer {
    /// Holds pointer `id` at `position` (view coordinates); it replaces any other.
    pub fn hold(&mut self, id: i32, position: (f64, f64)) {
        self.held = Some(HeldPointer { id, position });
    }

    /// Moves pointer `id`, if it is the one held.
    pub fn move_to(&mut self, id: i32, position: (f64, f64)) {
        if let Some(held) = self.held.as_mut().filter(|held| held.id == id) {
            held.position = position;
        }
    }

    /// Lets go of pointer `id`, if it is the one held.
    pub fn lift(&mut self, id: i32) {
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
    fn converts_client_positions_to_view_coordinates() {
        // A canvas of 1600 × 900 pixels shown at 800 × 450 CSS pixels (pixel ratio 2), 10 px from the left.
        let rect = ClientRect {
            left: 10.0,
            top: 0.0,
            width: 800.0,
            height: 450.0,
        };
        let viewport = Viewport::fit(1600.0, 900.0);
        let view = client_to_view((410.0, 225.0), &rect, 1600.0, 900.0, &viewport);
        assert_eq!(view, (400.0, 225.0));
    }

    #[test]
    fn converts_positions_in_the_letterbox() {
        // A tall canvas: the view is centred vertically.
        let rect = ClientRect {
            left: 0.0,
            top: 0.0,
            width: 400.0,
            height: 600.0,
        };
        let viewport = Viewport::fit(400.0, 600.0);
        let view = client_to_view((0.0, 187.5), &rect, 400.0, 600.0, &viewport);
        assert_eq!(view, (0.0, 0.0));
    }

    #[test]
    fn follows_only_the_held_pointer() {
        let mut pointer = Pointer::default();
        pointer.move_to(1, (5.0, 5.0));
        assert_eq!(pointer.position(), None, "not held");
        pointer.hold(1, (10.0, 20.0));
        pointer.move_to(2, (30.0, 40.0));
        assert_eq!(pointer.position(), Some((10.0, 20.0)));
        pointer.move_to(1, (50.0, 60.0));
        assert_eq!(pointer.position(), Some((50.0, 60.0)));
        pointer.lift(2);
        assert!(pointer.position().is_some(), "another pointer lifted");
        pointer.lift(1);
        assert_eq!(pointer.position(), None);
    }

    #[test]
    fn the_most_recent_pointer_wins() {
        let mut pointer = Pointer::default();
        pointer.hold(1, (10.0, 20.0));
        pointer.hold(2, (30.0, 40.0));
        pointer.lift(1);
        assert_eq!(pointer.position(), Some((30.0, 40.0)));
    }
}
