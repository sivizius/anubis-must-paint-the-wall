//! Keeps the screen awake while a game is running (#34), with the Screen Wake
//! Lock API: phones would otherwise dim and lock while someone plays with a gamepad.
//!
//! The lock is wanted while a game runs on a visible page. Requesting it is
//! asynchronous, so the lock may arrive when it is no longer wanted; then it is
//! released at once. A refused request is not repeated until the lock is
//! wanted again (a new game, or the page coming back).

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Navigator;

#[derive(Debug, Default)]
struct LockState {
    wanted: bool,
    /// A request is on its way.
    requesting: bool,
    /// The `WakeLockSentinel` held.
    sentinel: Option<JsValue>,
}

pub struct ScreenWakeLock {
    state: Rc<RefCell<LockState>>,
    on_granted: Closure<dyn FnMut(JsValue)>,
    /// Ignores refused requests and failed releases (e.g. by a permissions policy or a low battery).
    ignore: Closure<dyn FnMut(JsValue)>,
}

impl ScreenWakeLock {
    pub fn new() -> Self {
        let state = Rc::new(RefCell::new(LockState::default()));
        let granted_state = Rc::clone(&state);
        let on_granted = Closure::new(move |sentinel: JsValue| {
            let mut state = granted_state.borrow_mut();
            state.requesting = false;
            if state.wanted {
                state.sentinel = Some(sentinel);
            } else {
                release(&sentinel, None);
            }
        });
        let refused_state = Rc::clone(&state);
        let ignore = Closure::new(move |_: JsValue| {
            refused_state.borrow_mut().requesting = false;
        });
        Self {
            state,
            on_granted,
            ignore,
        }
    }

    /// Requests the lock when it becomes wanted, and releases it when it no longer is.
    pub fn set_wanted(&self, navigator: &Navigator, wanted: bool) {
        let mut state = self.state.borrow_mut();
        if state.wanted == wanted {
            return;
        }
        state.wanted = wanted;
        if !wanted {
            if let Some(sentinel) = state.sentinel.take() {
                release(&sentinel, Some(&self.ignore));
            }
        } else if !state.requesting && state.sentinel.is_none() {
            state.requesting = self.request(navigator);
        }
    }

    /// Requests a screen wake lock; returns whether the request is on its way.
    fn request(&self, navigator: &Navigator) -> bool {
        let Some(wake_lock) = Reflect::get(navigator, &JsValue::from_str("wakeLock"))
            .ok()
            .filter(JsValue::is_object)
        else {
            return false; // not supported
        };
        let promise = call(&wake_lock, "request", &JsValue::from_str("screen"));
        match promise.and_then(|promise| promise.dyn_into::<Promise>().ok()) {
            Some(promise) => {
                let _ = promise.then2(&self.on_granted, &self.ignore);
                true
            }
            None => false,
        }
    }
}

/// Releases a `WakeLockSentinel`, ignoring failures if `ignore` is given.
fn release(sentinel: &JsValue, ignore: Option<&Closure<dyn FnMut(JsValue)>>) {
    let released = call(sentinel, "release", &JsValue::UNDEFINED);
    if let (Some(promise), Some(ignore)) = (released, ignore)
        && let Ok(promise) = promise.dyn_into::<Promise>()
    {
        let _ = promise.catch(ignore);
    }
}

/// Calls `method` of `target` with one argument, if it has such a method and it does not throw.
fn call(target: &JsValue, method: &str, argument: &JsValue) -> Option<JsValue> {
    Reflect::get(target, &JsValue::from_str(method))
        .ok()?
        .dyn_into::<Function>()
        .ok()?
        .call1(target, argument)
        .ok()
}
