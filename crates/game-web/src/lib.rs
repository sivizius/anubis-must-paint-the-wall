//! Browser layer of Anubis MUST Paint the Wall, compiled to WebAssembly.
//!
//! For now it only proves that the build works: it draws a placeholder on the
//! canvas. The main loop, input and drawing follow (see `docs/adr/0001-rust-wasm.md`).

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or("no document")?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("game")
        .ok_or("no canvas")?
        .dyn_into()?;
    canvas.set_width(game_core::VIEW_WIDTH as u32);
    canvas.set_height(game_core::VIEW_HEIGHT as u32);
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or("no 2D context")?
        .dyn_into()?;
    ctx.set_fill_style_str("#09090b");
    ctx.fill_rect(0.0, 0.0, game_core::VIEW_WIDTH, game_core::VIEW_HEIGHT);
    ctx.set_fill_style_str("#eab308");
    ctx.set_font("bold 28px system-ui, sans-serif");
    ctx.set_text_align("center");
    ctx.fill_text(
        "Anubis MUST Paint the Wall: the Rust version is on its way",
        game_core::VIEW_WIDTH / 2.0,
        game_core::VIEW_HEIGHT / 2.0,
    )?;
    Ok(())
}
