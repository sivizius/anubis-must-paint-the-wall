//! Fitting the view into the canvas, and starting a frame.

use game_core::{VIEW_HEIGHT, VIEW_WIDTH};

use crate::canvas::{Canvas, LineJoin};
use crate::palette::BACKGROUND;

/// Maps view coordinates to canvas pixels: the view as large as fits, centred (letterboxed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl Viewport {
    /// Fits the 800 × 450 view into a canvas of `width` × `height` pixels.
    pub fn fit(width: f64, height: f64) -> Self {
        let scale = (width / VIEW_WIDTH).min(height / VIEW_HEIGHT);
        Self {
            scale,
            offset_x: (width - VIEW_WIDTH * scale) * 0.5,
            offset_y: (height - VIEW_HEIGHT * scale) * 0.5,
        }
    }

    /// The view coordinates of a canvas pixel.
    pub fn to_view(&self, x: f64, y: f64) -> (f64, f64) {
        (
            (x - self.offset_x) / self.scale,
            (y - self.offset_y) / self.scale,
        )
    }
}

/// Clears the whole canvas (`width` × `height` pixels) and sets it up for drawing in view coordinates.
pub fn begin_frame(canvas: &mut dyn Canvas, viewport: &Viewport, width: f64, height: f64) {
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    canvas.set_fill(&BACKGROUND.into());
    canvas.fill_rect(0.0, 0.0, width, height);
    canvas.set_transform(
        viewport.scale,
        0.0,
        0.0,
        viewport.scale,
        viewport.offset_x,
        viewport.offset_y,
    );
    canvas.set_line_join(LineJoin::Round);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letterboxes_wide_screens() {
        let viewport = Viewport::fit(1000.0, 450.0);
        assert_eq!(viewport.scale, 1.0);
        assert_eq!((viewport.offset_x, viewport.offset_y), (100.0, 0.0));
        assert_eq!(viewport.to_view(100.0, 0.0), (0.0, 0.0));
    }

    #[test]
    fn letterboxes_tall_screens() {
        let viewport = Viewport::fit(400.0, 600.0);
        assert_eq!(viewport.scale, 0.5);
        assert_eq!((viewport.offset_x, viewport.offset_y), (0.0, 187.5));
    }
}
