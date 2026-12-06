//! Calling browser APIs that may be missing: they are looked up by name, so
//! that the game runs on in browsers without them, and tools can stand in for them.

use std::cell::Cell;
use std::rc::Rc;

use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

/// The member `name` of `target`, if it is an object (or a function).
pub fn object_member(target: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(target, &JsValue::from_str(name))
        .ok()
        .filter(|member| member.is_object() || member.is_function())
}

/// Whether `target` has a method `name`.
pub fn has_method(target: &JsValue, name: &str) -> bool {
    Reflect::get(target, &JsValue::from_str(name)).is_ok_and(|member| member.is_function())
}

/// Calls `method` of `target` with `arguments`, if it has such a method and it does not throw.
pub fn call_method(target: &JsValue, method: &str, arguments: &[JsValue]) -> Option<JsValue> {
    Reflect::get(target, &JsValue::from_str(method))
        .ok()?
        .dyn_into::<Function>()
        .ok()?
        .apply(target, &arguments.iter().collect::<Array>())
        .ok()
}

/// `new constructor(...arguments)`, if `constructor` is one and does not throw.
pub fn construct(constructor: &JsValue, arguments: &[JsValue]) -> Option<JsValue> {
    let constructor = constructor.dyn_ref::<Function>()?;
    Reflect::construct(constructor, &arguments.iter().collect::<Array>()).ok()
}

/// Sets `target.name` to `value`, ignoring failures.
pub fn set_member(target: &JsValue, name: &str, value: &JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(name), value);
}

/// A plain object with the given members.
pub fn plain_object(members: &[(&str, JsValue)]) -> JsValue {
    let object: JsValue = js_sys::Object::new().into();
    for (name, value) in members {
        set_member(&object, name, value);
    }
    object
}

/// Calls `on_settled` with whether the promise `value` (if it is one) was fulfilled.
pub fn when_settled(
    value: Option<JsValue>,
    on_settled: impl FnOnce(Result<JsValue, JsValue>) + 'static,
) {
    let Some(promise) = value.and_then(|value| value.dyn_into::<Promise>().ok()) else {
        return;
    };
    let on_settled = Rc::new(Cell::new(Some(on_settled)));
    let on_rejected = Rc::clone(&on_settled);
    let fulfilled = Closure::once(move |value: JsValue| {
        if let Some(on_settled) = on_settled.take() {
            on_settled(Ok(value));
        }
    });
    let rejected = Closure::once(move |reason: JsValue| {
        if let Some(on_settled) = on_rejected.take() {
            on_settled(Err(reason));
        }
    });
    let _ = promise.then2(&fulfilled, &rejected);
    // Each runs at most once; the browser holds them until the promise settles.
    fulfilled.forget();
    rejected.forget();
}

/// Keeps a refused request (a promise, if it is one) from showing up as an unhandled rejection.
pub fn ignore_refusal(value: Option<JsValue>) {
    when_settled(value, |_| {});
}

/// The `name` of an error, e.g. `"AbortError"`.
pub fn error_name(error: &JsValue) -> Option<String> {
    Reflect::get(error, &JsValue::from_str("name"))
        .ok()?
        .as_string()
}
