//! Colours used across the drawing, as in `COLOR` of the JavaScript version.

use game_core::Rgb;

use crate::canvas::Rgba;

/// Around the view, where the screen's shape differs from 16:9.
pub const BACKGROUND: Rgb = Rgb::hex("#09090b");
pub const GOLD: Rgb = Rgb::hex("#eab308");
pub const BRIGHT_GOLD: Rgb = Rgb::hex("#facc15");
pub const DARK_GOLD: Rgb = Rgb::hex("#ca8a04");
/// The bare, unpainted wall.
pub const WALL_COLOUR: Rgb = Rgb::hex("#e4e4e7");
pub const WHITE: Rgb = Rgb::hex("#ffffff");
/// Shadows on the floor.
pub const SHADOW: Rgba = Rgba::new(Rgb::hex("#000000"), 0.3);
