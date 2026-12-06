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
pub const BLACK: Rgb = Rgb::hex("#000000");
/// Shadows on the floor.
pub const SHADOW: Rgba = Rgba::new(BLACK, 0.3);
/// Fur of Anubis and the cat.
pub const FUR: Rgb = Rgb::hex("#18181b");
/// Anubis' kilt.
pub const LINEN: Rgb = Rgb::hex("#f4f4f5");
/// The bristles of a brush without paint.
pub const EMPTY_BRUSH: Rgb = Rgb::hex("#3f3f46");
pub const DANGER: Rgb = Rgb::hex("#ef4444");
pub const ACCENT: Rgb = Rgb::hex("#0284c7");
pub const HIGHLIGHT: Rgb = Rgb::hex("#38bdf8");
