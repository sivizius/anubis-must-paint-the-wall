//! Browser layer of Anubis MUST Paint the Wall, compiled to WebAssembly.
//!
//! It runs the core's game (`game-core`) in fixed steps on every animation
//! frame, reads the keyboard, pointer, touch controls and gamepads into its
//! input, draws it with `game-render` on the page's canvas, plays music and
//! sound effects, remembers the paint selection and the sound switches, and
//! offers a debug API for the browser tools as `window.anubis`.
//! See `docs/adr/0001-rust-wasm.md`.
//!
//! Vibration, gamepad rumble and the screen wake lock are in `device`; deep
//! presses for the game's secrets are detected in `force_touch`. Full screen
//! is in `full_screen`, sharing the result in `share`, and the media controls
//! for the music in `audio`.

mod app;
mod audio;
mod canvas;
mod debug;
mod device;
mod events;
mod force_touch;
mod full_screen;
mod input;
mod js;
mod main_loop;
mod page;
mod share;
mod storage;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::app::{App, with_app};
use crate::page::Page;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let page = Page::find(&window)?;
    let context: CanvasRenderingContext2d = page
        .canvas
        .get_context("2d")?
        .ok_or("no 2D context")?
        .dyn_into()?;
    events::listen_to_everything(&window, &page)?;
    force_touch::listen_for_deep_presses(&page);
    device::listen(&window, &window.document().ok_or("no document")?);
    audio::listen_for_gestures(&window);
    App::start(&window, page, context);
    debug::install(&window)?;
    page::register_service_worker(&window);
    main_loop::run(&window, |now| {
        with_app(|app| app.frame(now));
    })
}
