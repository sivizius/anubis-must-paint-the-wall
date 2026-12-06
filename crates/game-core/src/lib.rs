//! Game logic of Anubis MUST Paint the Wall.
//!
//! Everything that decides what happens in the game lives here, without any
//! browser dependency, so it can be tested with plain `cargo test`. The
//! drawing (`game-render`) and the browser layer (`game-web`) build on it.
//! See `docs/adr/0001-rust-wasm.md`.
//!
//! The browser layer creates a [`Game`], calls [`Game::update`] with the
//! [`Input`] of each step, reacts to the returned [`Event`]s and draws the
//! state from the getters.

pub mod colour;
pub mod config;
pub mod day;
mod game;
mod input;
mod json;
pub mod layout;
pub mod outcome;
pub mod paint;
pub mod paint_layer;
mod rng;
mod secrets;
pub mod share;
mod update;
pub mod world;

pub use colour::Rgb;
pub use config::{Config, MAX_PAINT};
pub use game::Game;
pub use input::Input;
pub use layout::{VIEW_HEIGHT, VIEW_WIDTH};
pub use outcome::{EndScreen, Event, Outcome, format_time};
pub use paint::{PAINTS, Paint, PaintId, PaintSelection};
pub use paint_layer::PaintLayer;
pub use secrets::{CAT_DELIGHT_DURATION, SLEEPING_CAT_AREA, SUN_PRESS_RADIUS};
pub use share::{DayResult, GAME_URL, SHARE_TITLE};
pub use update::BrushPosition;
pub use world::{Bucket, Cat, CatState, Facing, Ladder, Player, PlayerState};
