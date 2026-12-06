//! Where things are: the fixed layout of the game, in view units.
//!
//! The view is 800 × 450 units; the browser (or a desktop window) scales it
//! to the screen. The wall has its own, wall-local coordinates for the paint.

/// Width of the game's view.
pub const VIEW_WIDTH: f64 = 800.0;
/// Height of the game's view.
pub const VIEW_HEIGHT: f64 = 450.0;

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// Whether a point lies inside, edges included (like clicks on buttons).
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }
}

/// The wall that has to be painted, in view coordinates.
pub const WALL: Rect = Rect::new(60.0, 40.0, 680.0, 350.0);

/// The windows, in wall-local coordinates. They cannot be painted.
pub const WINDOWS: [Rect; 2] = [
    Rect::new(150.0, 78.0, 92.0, 92.0),
    Rect::new(438.0, 78.0, 92.0, 92.0),
];

/// Whether a wall-local pixel belongs to a window (right and bottom edges excluded).
pub fn is_in_window(wx: f64, wy: f64) -> bool {
    WINDOWS
        .iter()
        .any(|w| wx >= w.x && wx < w.right() && wy >= w.y && wy < w.bottom())
}

/// Top edge of the floor strip.
pub const FLOOR_Y: f64 = WALL.y + WALL.height;
/// The line characters stand on.
pub const GROUND_Y: f64 = FLOOR_Y + 12.0;

/// The "Try Again" / "Play Again" button on the end screen.
pub const RETRY_BUTTON: Rect = Rect::new(310.0, 274.0, 180.0, 46.0);
/// The "Share" button on the end screen, below the retry button.
pub const SHARE_BUTTON: Rect = Rect::new(340.0, 332.0, 120.0, 36.0);

/// The bar showing the paint left on the brush.
pub const PAINT_BAR: Rect = Rect::new(418.0, 12.0, 140.0, 16.0);

/// Paint swatches in the top right corner of the HUD.
pub const PAINT_SWATCH_X: f64 = 584.0;
pub const PAINT_SWATCH_Y: f64 = 11.0;
pub const PAINT_SWATCH_SIZE: f64 = 18.0;
pub const PAINT_SWATCH_GAP: f64 = 5.0;

/// The n-th paint swatch.
pub fn paint_swatch_rect(index: usize) -> Rect {
    Rect::new(
        PAINT_SWATCH_X + index as f64 * (PAINT_SWATCH_SIZE + PAINT_SWATCH_GAP),
        PAINT_SWATCH_Y,
        PAINT_SWATCH_SIZE,
        PAINT_SWATCH_SIZE,
    )
}

/// The area that reacts to clicks and taps on the n-th swatch: a bit larger than the swatch.
pub fn paint_swatch_hit_rect(index: usize) -> Rect {
    let rect = paint_swatch_rect(index);
    let pad_x = PAINT_SWATCH_GAP / 2.0;
    Rect::new(
        rect.x - pad_x,
        0.0,
        rect.width + 2.0 * pad_x,
        rect.y + rect.height + 10.0,
    )
}

/// Torches in wall brackets left and right of the wall.
pub const TORCHES: [(f64, f64); 2] = [
    (WALL.x - 30.0, WALL.y + 170.0),
    (WALL.x + WALL.width + 30.0, WALL.y + 170.0),
];

// ---- The view through the windows -------------------------------------------

/// Top edge of the windows, in view coordinates.
pub const WINDOW_TOP_Y: f64 = WALL.y + WINDOWS[0].y;
/// The horizon seen through the windows, in view coordinates.
pub const HORIZON_Y: f64 = WALL.y + WINDOWS[0].y + WINDOWS[0].height * 0.72;

/// The arc that sun and moon follow: rising in the left window, setting in the right one.
pub const SKY_ARC_FROM_X: f64 = WALL.x + 155.0;
pub const SKY_ARC_TO_X: f64 = WALL.x + 525.0;
pub const SKY_ARC_HEIGHT: f64 = 150.0;

/// The panorama behind both windows; things moving across it wrap around.
pub const PANORAMA_LEFT: f64 = WALL.x + 140.0;
pub const PANORAMA_RIGHT: f64 = WALL.x + 540.0;
pub const PANORAMA_WIDTH: f64 = PANORAMA_RIGHT - PANORAMA_LEFT;

/// The Nile, as a band below the horizon.
pub const NILE_TOP: f64 = HORIZON_Y + 16.0;
pub const NILE_BOTTOM: f64 = HORIZON_Y + 21.0;

/// Wraps an ever-growing x position around the panorama.
pub fn wrap_across_panorama(x: f64) -> f64 {
    PANORAMA_LEFT + ((x - PANORAMA_LEFT) % PANORAMA_WIDTH + PANORAMA_WIDTH) % PANORAMA_WIDTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_is_16_by_9() {
        assert!((VIEW_WIDTH / VIEW_HEIGHT - 16.0 / 9.0).abs() < 1e-9);
    }

    #[test]
    fn windows_are_inside_the_wall() {
        for w in WINDOWS {
            assert!(w.x >= 0.0 && w.right() <= WALL.width);
            assert!(w.y >= 0.0 && w.bottom() <= WALL.height);
        }
        assert!(is_in_window(150.0, 78.0));
        assert!(!is_in_window(242.0, 100.0), "right edge excluded");
    }

    #[test]
    fn horizon_matches_the_javascript_version() {
        assert!((HORIZON_Y - 184.24).abs() < 1e-9);
    }

    #[test]
    fn swatches_and_their_hit_areas() {
        assert_eq!(paint_swatch_rect(0), Rect::new(584.0, 11.0, 18.0, 18.0));
        assert_eq!(paint_swatch_rect(2).x, 630.0);
        let hit = paint_swatch_hit_rect(0);
        assert!(hit.contains(582.0, 0.0) && hit.contains(593.0, 39.0));
    }

    #[test]
    fn the_end_screen_buttons_do_not_overlap() {
        assert!(SHARE_BUTTON.y > RETRY_BUTTON.bottom());
        assert!(SHARE_BUTTON.bottom() < WALL.bottom(), "above the floor");
        let centre = |rect: Rect| rect.x + rect.width / 2.0;
        assert_eq!(centre(SHARE_BUTTON), centre(RETRY_BUTTON));
    }

    #[test]
    fn wrapping_across_the_panorama() {
        assert_eq!(
            wrap_across_panorama(PANORAMA_LEFT + 10.0),
            PANORAMA_LEFT + 10.0
        );
        assert!(
            (wrap_across_panorama(PANORAMA_RIGHT + 10.0) - (PANORAMA_LEFT + 10.0)).abs() < 1e-9
        );
        assert!(
            (wrap_across_panorama(PANORAMA_LEFT - 10.0) - (PANORAMA_RIGHT - 10.0)).abs() < 1e-9
        );
    }
}
