//! Game logic of Anubis MUST Paint the Wall.
//!
//! Everything that decides what happens in the game lives here, without any
//! browser dependency, so it can be tested with plain `cargo test`. The
//! drawing (`game-render`) and the browser layer (`game-web`) build on it.
//! See `docs/adr/0001-rust-wasm.md`.

pub mod colour;
pub mod day;
mod json;
pub mod layout;
pub mod paint;

pub use colour::Rgb;
pub use layout::{VIEW_HEIGHT, VIEW_WIDTH};
pub use paint::{PAINTS, Paint, PaintId, PaintSelection};
