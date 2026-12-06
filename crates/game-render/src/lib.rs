//! Drawing of Anubis MUST Paint the Wall.
//!
//! All drawing is written once, against the small [`Canvas`] trait: the browser
//! implements it on its 2D canvas (`game-web`), a native backend can follow.
//! See `docs/adr/0001-rust-wasm.md`, section 3.
//!
//! [`GameRenderer::draw`] draws a whole frame, in the order of the JavaScript
//! version: the room with the cat, the ladder and the bucket, then Anubis, the
//! lighting of the room, the HUD with the buttons in the margin, the end screen
//! once the game is over (or the pause screen while it is paused), and the
//! credits when they are open. The
//! scenery on its own ([`draw_room`], [`draw_room_lighting`]) depends only on
//! the time of day.

pub mod anubis;
pub mod canvas;
pub mod cat;
pub mod credits;
pub mod end_screen;
pub mod frame;
pub mod game_view;
pub mod hud;
pub mod image;
pub mod margin_buttons;
pub mod outside;
pub mod palette;
pub mod pause_screen;
pub mod props;
pub mod room;
pub mod shapes;

#[cfg(test)]
mod game_tests;
#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;

pub use canvas::{Canvas, Composite, Font, Gradient, LineJoin, Paint, Rgba, TextAlign};
pub use end_screen::ShareButton;
pub use frame::{Viewport, begin_frame};
pub use game_view::{GameRenderer, Overlay};
pub use image::RgbaImage;
pub use margin_buttons::{MarginButton, SoundSwitches};
pub use room::{draw_bed, draw_floor, draw_room_lighting, draw_wall};

use game_core::day::{Sky, sky_at};

/// The time, as far as the scenery is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// The time of day, from 0 (before sunrise) to 1 (deep night).
    pub day_progress: f64,
    /// Seconds since the start, for animations (clouds, birds, flames, …); keeps running after the game.
    pub scene_time: f64,
    /// How brightly the sun glows while Ra halts it, from 0 (not at all) to 1.
    pub sun_glow: f64,
}

impl Scene {
    pub fn sky(&self) -> Sky {
        sky_at(self.day_progress)
    }
}

/// The room behind the characters: the wall (with the paint layer, if any), the floor and the bed.
pub fn draw_room(canvas: &mut dyn Canvas, scene: &Scene, paint_layer: Option<&RgbaImage>) {
    draw_wall(canvas, scene, paint_layer);
    draw_floor(canvas);
    draw_bed(canvas);
}
