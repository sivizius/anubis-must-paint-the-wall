//! Full screen (#35), with the Fullscreen API: the key F, or the button in the
//! touch controls, enters and leaves it. On touch screens the game then turns
//! to landscape with the Screen Orientation API, where the browser allows it.
//!
//! It is only offered where the browser supports it (iPhones only allow it
//! for videos), and not when the game already fills the screen as an
//! installed app.

use wasm_bindgen::JsValue;
use web_sys::{Document, Window};

use crate::js::{call_method, has_method, ignore_refusal, object_member};

/// The media query of an app installed to run in full screen (`display` in the manifest).
const INSTALLED_FULL_SCREEN_QUERY: &str = "(display-mode: fullscreen)";
/// The media query of a touch screen, where the controls are on the screen.
const TOUCH_SCREEN_QUERY: &str = "(pointer: coarse)";
const LANDSCAPE: &str = "landscape";

/// Whether the browser supports full screen and the game does not fill the screen already.
pub fn is_offered(window: &Window) -> bool {
    let Some(document) = window.document() else {
        return false;
    };
    is_supported(&document)
        && (is_active(&document) || !matches_media(window, INSTALLED_FULL_SCREEN_QUERY))
}

/// Whether the page is shown in full screen through the Fullscreen API.
pub fn is_active(document: &Document) -> bool {
    document.fullscreen_element().is_some()
}

/// `document.fullscreenEnabled`, read by name: it is missing where full screen is not supported.
fn is_supported(document: &Document) -> bool {
    js_sys::Reflect::get(document, &JsValue::from_str("fullscreenEnabled"))
        .is_ok_and(|enabled| enabled.as_bool() == Some(true))
}

/// Enters full screen, or leaves it. Browsers only allow entering it on a key press, click or tap.
pub fn toggle(window: &Window) {
    if !is_offered(window) {
        return;
    }
    let Some(document) = window.document() else {
        return;
    };
    if is_active(&document) {
        ignore_refusal(call_method(&document, "exitFullscreen", &[]));
    } else if let Some(root) = document.document_element() {
        ignore_refusal(call_method(&root, "requestFullscreen", &[]));
    }
}

/// After entering full screen on a touch screen, turns the game to landscape;
/// refusals (most desktop browsers, some phones) are ignored. Leaving full screen unlocks it.
pub fn full_screen_changed(window: &Window) {
    let entered = window
        .document()
        .is_some_and(|document| is_active(&document));
    if !entered || !matches_media(window, TOUCH_SCREEN_QUERY) {
        return;
    }
    let orientation =
        object_member(window, "screen").and_then(|screen| object_member(&screen, "orientation"));
    if let Some(orientation) = orientation.filter(|orientation| has_method(orientation, "lock")) {
        ignore_refusal(call_method(
            &orientation,
            "lock",
            &[JsValue::from_str(LANDSCAPE)],
        ));
    }
}

/// Whether the media query `query` matches.
fn matches_media(window: &Window, query: &str) -> bool {
    call_method(window, "matchMedia", &[JsValue::from_str(query)])
        .and_then(|list| js_sys::Reflect::get(&list, &JsValue::from_str("matches")).ok())
        .is_some_and(|matches| matches.as_bool() == Some(true))
}
