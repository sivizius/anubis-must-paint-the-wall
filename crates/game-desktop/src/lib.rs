//! The native desktop app of Anubis MUST Paint the Wall: no browser, no web
//! view; native Rust from the game logic to the pixels (#54).
//!
//! The game (`game-core`) is drawn by `game-render` on tiny-skia
//! (`game-render-skia`), and the pixels are shown in a window opened with
//! winit, through softbuffer. Keyboard, mouse, touch and gamepads (gilrs) are
//! mapped like in the browser version (`game-web`), and the settings are kept
//! in the platform's configuration directory.
//!
//! - [`app`]: the running game and what each input does, independent of the window.
//! - [`window`]: the window and its events, and the main loop (winit, softbuffer).
//! - [`devices`]: the gamepads and their motors (gilrs).
//! - [`audio`]: where the sound attaches ([`audio::GameAudio`]): the native sound
//!   (`game-audio-native`), or silence without a sound output.

pub mod app;
pub mod audio;
pub mod devices;
pub mod haptics;
pub mod input;
pub mod main_loop;
pub mod pixels;
pub mod settings;
pub mod share;
pub mod window;
