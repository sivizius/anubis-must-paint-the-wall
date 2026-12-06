//! Sharing the result from the end screen (#37): with the Web Share API, along
//! with a picture of the painted wall where files can be shared; elsewhere the
//! text and the link are copied to the clipboard, and the button says "Copied!"
//! for a moment.

use game_core::{DayResult, GAME_URL, Game, SHARE_TITLE};
use game_render::{GameRenderer, ShareButton, Viewport, begin_frame};
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Navigator, Window};

use crate::app::with_app;
use crate::canvas::WebCanvas;
use crate::js::{
    call_method, construct, error_name, has_method, object_member, plain_object, when_settled,
};

/// How long the share button says "Copied!", in milliseconds.
const COPIED_SHOWN_FOR: f64 = 2000.0;
/// The size of the shared picture, in pixels (the view at 1.6 times its size).
const PICTURE_WIDTH: u32 = 1280;
const PICTURE_HEIGHT: u32 = 720;
const PICTURE_TYPE: &str = "image/png";
const PICTURE_NAME: &str = "anubis-must-paint-the-wall.png";
/// The error of a share the player cancelled; anything else falls back to copying.
const CANCELLED: &str = "AbortError";

/// How the platform shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    /// `navigator.share`, the system's share sheet.
    ShareSheet,
    /// `navigator.clipboard.writeText`.
    Clipboard,
    Unsupported,
}

/// Sharing, and whether the result was just copied.
pub struct Sharing {
    method: Method,
    can_copy: bool,
    /// The timestamp of the last frame, and when the result was last copied (milliseconds).
    now: f64,
    copied_at: Option<f64>,
}

impl Sharing {
    pub fn new(window: &Window) -> Self {
        let navigator = window.navigator();
        let can_copy = clipboard(&navigator).is_some();
        let method = if has_method(&navigator, "share") {
            Method::ShareSheet
        } else if can_copy {
            Method::Clipboard
        } else {
            Method::Unsupported
        };
        Self {
            method,
            can_copy,
            now: 0.0,
            copied_at: None,
        }
    }

    /// Once per animation frame, at timestamp `now` (milliseconds).
    pub fn frame(&mut self, now: f64) {
        self.now = now;
    }

    /// How the end screen shows the share button.
    pub fn button(&self) -> ShareButton {
        let copied_recently = self
            .copied_at
            .is_some_and(|copied_at| self.now - copied_at < COPIED_SHOWN_FOR);
        match self.method {
            Method::Unsupported => ShareButton::Hidden,
            _ if copied_recently => ShareButton::Copied,
            _ => ShareButton::Share,
        }
    }

    /// The result was copied to the clipboard.
    fn copied(&mut self) {
        self.copied_at = Some(self.now);
    }

    /// Shares the result of the game that ended; call it on a key press, click or tap.
    pub fn share(&self, window: &Window, game: &Game, renderer: &GameRenderer) {
        let Some(result) = game.day_result() else {
            return;
        };
        let navigator = window.navigator();
        match self.method {
            Method::ShareSheet => {
                let picture = picture_of(window, game, renderer);
                share_with_sheet(&navigator, &result, picture, self.can_copy);
            }
            Method::Clipboard => copy(&navigator, &result),
            Method::Unsupported => {}
        }
    }
}

/// `navigator.clipboard`, if it can write text.
fn clipboard(navigator: &Navigator) -> Option<JsValue> {
    object_member(navigator, "clipboard").filter(|clipboard| has_method(clipboard, "writeText"))
}

/// The text with the link, for the clipboard.
fn text_with_link(result: &DayResult) -> String {
    format!("{}\n{GAME_URL}", result.share_text())
}

/// Opens the share sheet; if the browser refuses (rather than the player cancelling), copies instead.
fn share_with_sheet(
    navigator: &Navigator,
    result: &DayResult,
    picture: Option<JsValue>,
    can_copy: bool,
) {
    let mut data = vec![
        ("title", JsValue::from_str(SHARE_TITLE)),
        ("text", JsValue::from_str(&result.share_text())),
        ("url", JsValue::from_str(GAME_URL)),
    ];
    if let Some(picture) = picture.filter(|picture| can_share_files(navigator, picture)) {
        data.push(("files", Array::of1(&picture).into()));
    }
    let shared = call_method(navigator, "share", &[plain_object(&data)]);
    let navigator = navigator.clone();
    let result = *result;
    when_settled(shared, move |outcome| {
        let refused = outcome.is_err_and(|error| error_name(&error).as_deref() != Some(CANCELLED));
        if refused && can_copy {
            copy(&navigator, &result);
        }
    });
}

/// Whether the share sheet takes the picture: `navigator.canShare({ files })`.
fn can_share_files(navigator: &Navigator, picture: &JsValue) -> bool {
    let files = plain_object(&[("files", Array::of1(picture).into())]);
    call_method(navigator, "canShare", &[files]).is_some_and(|can| can.as_bool() == Some(true))
}

/// Copies the text and the link to the clipboard; the button says so once it worked.
fn copy(navigator: &Navigator, result: &DayResult) {
    let Some(clipboard) = clipboard(navigator) else {
        return;
    };
    let written = call_method(
        &clipboard,
        "writeText",
        &[JsValue::from_str(&text_with_link(result))],
    );
    when_settled(written, |outcome| {
        if outcome.is_ok() {
            with_app(|app| app.sharing.copied());
        }
    });
}

/// A picture of the painted wall, as a PNG `File`. It is made at once, as
/// browsers only open the share sheet straight after a key press, click or tap.
fn picture_of(window: &Window, game: &Game, renderer: &GameRenderer) -> Option<JsValue> {
    let document = window.document()?;
    let canvas: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(PICTURE_WIDTH);
    canvas.set_height(PICTURE_HEIGHT);
    let context: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let (width, height) = (f64::from(PICTURE_WIDTH), f64::from(PICTURE_HEIGHT));
    let mut web_canvas = WebCanvas::new(context, document);
    begin_frame(
        &mut web_canvas,
        &Viewport::fit(width, height),
        width,
        height,
    );
    renderer.draw_picture(&mut web_canvas, game);
    let data_url = canvas.to_data_url_with_type(PICTURE_TYPE).ok()?;
    let (_, base64) = data_url.split_once(',')?;
    let bytes = window.atob(base64).ok()?;
    file(&bytes, PICTURE_NAME, PICTURE_TYPE)
}

/// A `File` with the bytes of a binary string (as from `atob`).
fn file(binary: &str, name: &str, mime_type: &str) -> Option<JsValue> {
    let bytes: Vec<u8> = binary.chars().map(|byte| byte as u8).collect();
    let parts = Array::of1(&Uint8Array::from(bytes.as_slice()));
    let options = plain_object(&[("type", JsValue::from_str(mime_type))]);
    let constructor = object_member(&js_sys::global(), "File")?;
    construct(
        &constructor,
        &[parts.into(), JsValue::from_str(name), options],
    )
}
