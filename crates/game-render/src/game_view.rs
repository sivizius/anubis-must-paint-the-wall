//! Drawing a whole frame of the game: the interface between the drawing and
//! the browser (or desktop) layer.
//!
//! The platform layer owns a [`GameRenderer`] and calls [`GameRenderer::draw`]
//! once per frame with the game's state and a small [`Overlay`] of things only
//! the platform knows about.

use game_core::Game;

use crate::canvas::Canvas;
use crate::image::RgbaImage;
use crate::{Scene, draw_room, draw_room_lighting};

/// Things the platform layer knows and the drawing needs, besides the game itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overlay {
    /// Where the pointer is held on the canvas, in view coordinates (shown as a circle).
    pub pointer: Option<(f64, f64)>,
    /// Whether the paint layer changed since the last frame (`Game::take_paint_layer_dirty`).
    pub paint_layer_changed: bool,
}

/// Draws frames of the game, keeping what has to persist between frames (the
/// paint layer's image, so it is only uploaded again when it changed).
#[derive(Debug)]
pub struct GameRenderer {
    paint_layer: RgbaImage,
}

impl Default for GameRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl GameRenderer {
    pub fn new() -> Self {
        let width = game_core::layout::WALL.width as u32;
        let height = game_core::layout::WALL.height as u32;
        Self {
            paint_layer: RgbaImage::new(width, height),
        }
    }

    /// Draws one frame of the game in view coordinates (call `begin_frame` first).
    pub fn draw(&mut self, canvas: &mut dyn Canvas, game: &Game, overlay: &Overlay) {
        if overlay.paint_layer_changed {
            self.paint_layer
                .pixels_mut()
                .copy_from_slice(game.paint_layer().rgba());
        }
        let scene = Scene {
            day_progress: game.day_progress(),
            scene_time: game.scene_time(),
        };
        draw_room(canvas, &scene, Some(&self.paint_layer));
        // Still to come (#22): ladder, bucket and spilled paint, the cats, Anubis,
        // then the room lighting (already here), the HUD with the paint swatches,
        // the pointer circle, and the end screen.
        draw_room_lighting(canvas, &scene);
    }
}
