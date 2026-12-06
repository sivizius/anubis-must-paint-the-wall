//! Drawing a whole frame of the game: the interface between the drawing and
//! the browser (or desktop) layer.
//!
//! The platform layer owns a [`GameRenderer`] and calls [`GameRenderer::draw`]
//! once per frame with the game's state and a small [`Overlay`] of things only
//! the platform knows about.

use game_core::{CatState, Game, PlayerState};

use crate::anubis::draw_anubis;
use crate::canvas::{Canvas, LineJoin};
use crate::cat::{draw_delighted_cat, draw_sleeping_cat, draw_walking_cat};
use crate::credits::draw_credits;
use crate::end_screen::{ShareButton, draw_end_screen};
use crate::hud::draw_hud;
use crate::image::RgbaImage;
use crate::margin_buttons::{SoundSwitches, draw_margin_buttons};
use crate::outside::halted_sun_glow;
use crate::pause_screen::draw_pause_screen;
use crate::props::{draw_bucket, draw_ladder, draw_spilled_paint};
use crate::{Scene, draw_room, draw_room_lighting};

/// Things the platform layer knows and the drawing needs, besides the game itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overlay {
    /// Where the pointer is held on the canvas, in view coordinates (shown as a circle).
    pub pointer: Option<(f64, f64)>,
    /// Whether the paint layer changed since the last frame (`Game::take_paint_layer_dirty`).
    pub paint_layer_changed: bool,
    /// Whether the action is held (key, paint button, pointer or gamepad), so
    /// that Anubis reaches out with the brush while climbing.
    pub action_held: bool,
    /// Which sounds are on, for the buttons in the margin.
    pub sound: SoundSwitches,
    /// Whether the credits are shown.
    pub credits_open: bool,
    /// The end screen's share button.
    pub share: ShareButton,
}

/// Draws frames of the game, keeping what has to persist between frames (the
/// paint layer's image, so it is only uploaded again when it changed).
#[derive(Debug)]
pub struct GameRenderer {
    pub(crate) paint_layer: RgbaImage,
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

    /// Draws one frame of the game in view coordinates (call `begin_frame` first),
    /// in the order of `draw` in the JavaScript version.
    pub fn draw(&mut self, canvas: &mut dyn Canvas, game: &Game, overlay: &Overlay) {
        if overlay.paint_layer_changed {
            self.paint_layer
                .pixels_mut()
                .copy_from_slice(game.paint_layer().rgba());
        }
        self.draw_scene(canvas, game, overlay.action_held);
        draw_hud(canvas, game, overlay.pointer);
        draw_margin_buttons(canvas, overlay.sound);
        if let Some(end_screen) = game.end_screen() {
            draw_end_screen(canvas, &end_screen, overlay.share);
        }
        if overlay.credits_open {
            draw_credits(canvas);
        } else if game.is_paused() {
            draw_pause_screen(canvas);
        }
    }

    /// A picture of the room with the painted wall, without the HUD and the end
    /// screen: for sharing the result. Shows the paint layer as of the last frame.
    pub fn draw_picture(&self, canvas: &mut dyn Canvas, game: &Game) {
        self.draw_scene(canvas, game, false);
    }

    /// The room, the cat and Anubis, lit by the time of day.
    fn draw_scene(&self, canvas: &mut dyn Canvas, game: &Game, action_held: bool) {
        let scene = Scene {
            day_progress: game.day_progress(),
            scene_time: game.scene_time(),
            sun_glow: halted_sun_glow(game.sun_halt_left()),
        };
        canvas.set_line_join(LineJoin::Round);
        self.draw_environment(canvas, game, &scene);
        draw_anubis(canvas, game, action_held);
        draw_room_lighting(canvas, &scene);
    }

    /// The room with everything in it, except Anubis.
    fn draw_environment(&self, canvas: &mut dyn Canvas, game: &Game, scene: &Scene) {
        draw_room(canvas, scene, Some(&self.paint_layer));
        let cat = game.cat();
        if cat.state == CatState::Sleeping {
            match game.cat_delight() {
                Some(progress) => draw_delighted_cat(canvas, progress),
                None => draw_sleeping_cat(canvas, game.scene_time()),
            }
        }
        let ladder_carried = game.player().state == PlayerState::MovingLadder;
        draw_ladder(canvas, game.ladder(), ladder_carried);
        draw_spilled_paint(canvas, game.bucket(), game.current_paint());
        draw_bucket(canvas, game.bucket(), game.current_paint());
        if cat.state == CatState::Walking {
            draw_walking_cat(canvas, cat);
        }
    }
}
