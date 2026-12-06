//! Listens for deep presses on the canvas (see `input/deep_press.rs`) and hands
//! them to the app, which reveals the game's secrets:
//!
//! - Force Touch trackpads (Safari on macOS): `webkitmouseforcedown`, once the
//!   force reaches `MouseEvent.WEBKIT_FORCE_AT_FORCE_MOUSE_DOWN`;
//! - pens: `PointerEvent.pressure` of pointers of the type "pen";
//! - pressure-sensitive screens (iPhones with 3D Touch): `Touch.force`.
//!
//! The non-standard properties are read by name, so browsers without them
//! simply never fire these events or report no force; nothing fails.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Reflect;
use wasm_bindgen::JsValue;
use web_sys::{Event, MouseEvent, PointerEvent};

use crate::app::with_app;
use crate::events::listen;
use crate::input::deep_press::DeepPresses;
use crate::page::Page;

/// The force of a Force Touch click, where `MouseEvent.WEBKIT_FORCE_AT_FORCE_MOUSE_DOWN` is missing.
const FORCE_AT_FORCE_MOUSE_DOWN: f64 = 2.0;
/// The pointer type of pens.
const PEN: &str = "pen";
/// Touch events that report a new force: `touchforcechange` is Safari's own.
const TOUCH_FORCE_EVENTS: [&str; 2] = ["touchmove", "touchforcechange"];
const TOUCH_END_EVENTS: [&str; 2] = ["touchend", "touchcancel"];

/// A number property of a JavaScript object, if it has one.
fn number(object: &JsValue, name: &str) -> Option<f64> {
    Reflect::get(object, &name.into()).ok()?.as_f64()
}

/// A deep press at a position in CSS pixels.
fn deep_press_at(client_x: f64, client_y: f64) {
    with_app(|app| {
        let position = app.page.client_to_view(client_x, client_y);
        app.deep_press(position);
    });
}

pub fn listen_for_deep_presses(page: &Page) {
    listen_to_force_touch(page);
    listen_to_pens(page);
    listen_to_touches(page);
}

fn listen_to_force_touch(page: &Page) {
    // Keeps macOS from looking up words or previewing links instead.
    listen(&page.canvas, "webkitmouseforcewillbegin", |event: Event| {
        event.prevent_default();
    });
    listen(&page.canvas, "webkitmouseforcedown", |event: MouseEvent| {
        let threshold =
            number(&event, "WEBKIT_FORCE_AT_FORCE_MOUSE_DOWN").unwrap_or(FORCE_AT_FORCE_MOUSE_DOWN);
        // The event itself means a force click; its force only has to agree, if it is told.
        let force = number(&event, "webkitForce").unwrap_or(threshold);
        if force >= threshold {
            deep_press_at(f64::from(event.client_x()), f64::from(event.client_y()));
        }
    });
}

fn listen_to_pens(page: &Page) {
    let pens = Rc::new(RefCell::new(DeepPresses::default()));
    let is_pen = |event: &PointerEvent| event.pointer_type() == PEN;
    let began = Rc::clone(&pens);
    listen(&page.canvas, "pointerdown", move |event: PointerEvent| {
        if is_pen(&event) {
            let pressure = f64::from(event.pressure());
            began.borrow_mut().begin(event.pointer_id(), pressure);
        }
    });
    let changed = Rc::clone(&pens);
    listen(&page.canvas, "pointermove", move |event: PointerEvent| {
        let pressure = f64::from(event.pressure());
        if is_pen(&event) && changed.borrow_mut().change(event.pointer_id(), pressure) {
            deep_press_at(f64::from(event.client_x()), f64::from(event.client_y()));
        }
    });
    for kind in ["pointerup", "pointercancel"] {
        let ended = Rc::clone(&pens);
        listen(&page.canvas, kind, move |event: PointerEvent| {
            ended.borrow_mut().end(event.pointer_id());
        });
    }
}

/// A touch of a touch event's `changedTouches`, read by its properties.
struct Touch {
    id: i32,
    force: f64,
    client_x: f64,
    client_y: f64,
}

/// The touches that changed in a touch event; none if it has no `changedTouches`.
fn changed_touches(event: &Event) -> Vec<Touch> {
    let Ok(touches) = Reflect::get(event, &"changedTouches".into()) else {
        return Vec::new();
    };
    let count = number(&touches, "length").unwrap_or(0.0) as u32;
    (0..count)
        .filter_map(|index| Reflect::get(&touches, &index.into()).ok())
        .filter_map(|touch| {
            Some(Touch {
                id: number(&touch, "identifier")? as i32,
                force: number(&touch, "force").unwrap_or(0.0),
                client_x: number(&touch, "clientX")?,
                client_y: number(&touch, "clientY")?,
            })
        })
        .collect()
}

fn listen_to_touches(page: &Page) {
    let touches = Rc::new(RefCell::new(DeepPresses::default()));
    let began = Rc::clone(&touches);
    listen(&page.canvas, "touchstart", move |event: Event| {
        for touch in changed_touches(&event) {
            began.borrow_mut().begin(touch.id, touch.force);
        }
    });
    for kind in TOUCH_FORCE_EVENTS {
        let changed = Rc::clone(&touches);
        listen(&page.canvas, kind, move |event: Event| {
            for touch in changed_touches(&event) {
                if changed.borrow_mut().change(touch.id, touch.force) {
                    deep_press_at(touch.client_x, touch.client_y);
                }
            }
        });
    }
    for kind in TOUCH_END_EVENTS {
        let ended = Rc::clone(&touches);
        listen(&page.canvas, kind, move |event: Event| {
            for touch in changed_touches(&event) {
                ended.borrow_mut().end(touch.id);
            }
        });
    }
}
