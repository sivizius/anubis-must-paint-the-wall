//! Phone vibration with the Vibration API, for cat logistics only (#31).
//!
//! The API only switches the motor on and off: a pattern alternates
//! milliseconds on and off, starting with on.

use js_sys::{Array, Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Navigator;

/// A vibration pattern: milliseconds on, off, on, …
pub type Pattern = &'static [u32];

/// Anubis picks up the cat: one short, gentle pulse.
pub const PICK_UP_PATTERN: Pattern = &[40];
/// The cat is back in its bed: two soft taps.
pub const PUT_DOWN_PATTERN: Pattern = &[25, 90, 25];

/// Vibrates in `pattern`; does nothing where the browser cannot vibrate (e.g. Safari on iOS).
pub fn vibrate(navigator: &Navigator, pattern: Pattern) {
    let Ok(vibrate) = Reflect::get(navigator, &JsValue::from_str("vibrate")) else {
        return;
    };
    let Some(vibrate) = vibrate.dyn_ref::<Function>() else {
        return;
    };
    let pattern: Array = pattern.iter().copied().map(JsValue::from).collect();
    // Browsers may refuse, e.g. before the first touch; that is fine.
    let _ = vibrate.call1(navigator, &pattern);
}
