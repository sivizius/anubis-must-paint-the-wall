//! The native drawing backend of Anubis MUST Paint the Wall: `game-render`'s
//! [`Canvas`](game_render::Canvas) on [tiny-skia](https://github.com/linebender/tiny-skia),
//! a pure-Rust 2D renderer on the CPU (see `docs/adr/0001-rust-wasm.md`, section 3).
//!
//! [`SkiaCanvas`] draws into a [`Pixmap`](tiny_skia::Pixmap) of any size; its
//! text uses the embedded Noto Sans. It follows the browser's 2D canvas closely,
//! though not to the pixel: `tests/screenshots.rs` compares whole frames of the
//! game with reference images.

mod blend;
mod image;
mod paint;
mod path;
mod rect;
mod skia_canvas;
mod text;

pub use skia_canvas::SkiaCanvas;
pub use tiny_skia;
