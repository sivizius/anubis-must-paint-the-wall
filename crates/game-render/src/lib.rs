//! Drawing of Anubis MUST Paint the Wall.
//!
//! All drawing is written once, against the small [`Canvas`] trait: the browser
//! implements it on its 2D canvas (`game-web`), a native backend can follow.
//! See `docs/adr/0001-rust-wasm.md`, section 3.
//!
//! So far this draws the scenery, which depends only on the time of day: the
//! wall with the view through its windows, the floor, the cat's bed, and the
//! torches with the lighting of the room.

pub mod canvas;
pub mod frame;
pub mod game_view;
pub mod image;
pub mod outside;
pub mod palette;
pub mod room;
pub mod shapes;

#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;

pub use canvas::{Canvas, Composite, Font, Gradient, LineJoin, Paint, Rgba, TextAlign};
pub use frame::{Viewport, begin_frame};
pub use game_view::{GameRenderer, Overlay};
pub use image::RgbaImage;
pub use room::{draw_bed, draw_floor, draw_room_lighting, draw_wall};

use game_core::day::{Sky, sky_at};

/// The time, as far as the scenery is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// The time of day, from 0 (before sunrise) to 1 (deep night).
    pub day_progress: f64,
    /// Seconds since the start, for animations (clouds, birds, flames, …); keeps running after the game.
    pub scene_time: f64,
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
