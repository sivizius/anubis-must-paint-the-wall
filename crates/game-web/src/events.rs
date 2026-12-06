//! The browser events the game listens to: keyboard, pointer on the canvas,
//! the colour picker, the on-screen touch controls, focus, full screen, and the
//! gestures it keeps from the browser. Each handler hands over to the [`App`].

use game_core::PaintId;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    AddEventListenerOptions, Document, Element, Event, EventTarget, KeyboardEvent, MouseEvent,
    PointerEvent, Window,
};

use crate::app::{App, with_app};
use crate::input::keyboard::{key_command, prevents_scrolling};
use crate::page::Page;

/// Events that end a pointer's touch on an element that captured it.
const POINTER_END_EVENTS: [&str; 3] = ["pointerup", "pointercancel", "lostpointercapture"];

/// Calls `handler` on every `kind` event of `target`, for as long as the page lives.
pub(crate) fn listen<E: JsCast>(
    target: &EventTarget,
    kind: &str,
    handler: impl FnMut(E) + 'static,
) {
    listen_with(target, kind, handler, &AddEventListenerOptions::new());
}

fn listen_with<E: JsCast>(
    target: &EventTarget,
    kind: &str,
    mut handler: impl FnMut(E) + 'static,
    options: &AddEventListenerOptions,
) {
    let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        handler(event.unchecked_into());
    });
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        kind,
        closure.as_ref().unchecked_ref(),
        options,
    );
    closure.forget();
}

/// Calls `handler` with the app on every `kind` event of `target`.
fn listen_with_app<E: JsCast + 'static>(
    target: &EventTarget,
    kind: &str,
    handler: impl Fn(&mut App, E) + 'static,
) {
    listen(target, kind, move |event: E| {
        with_app(|app| handler(app, event));
    });
}

/// The position of a pointer event, in CSS pixels.
fn client_position(event: &PointerEvent) -> (f64, f64) {
    (f64::from(event.client_x()), f64::from(event.client_y()))
}

/// Captures pointer `id` for `element`, so it keeps getting the pointer's events.
fn capture(element: &Element, id: i32) {
    let _ = element.set_pointer_capture(id);
}

pub fn listen_to_everything(window: &Window, page: &Page) -> Result<(), JsValue> {
    let document = window.document().ok_or("no document")?;
    listen_to_keyboard(window);
    listen_to_canvas(page);
    listen_to_custom_colour_input(page);
    listen_to_touch_button(page);
    listen_to_dpad(page);
    listen_to_small_buttons(page);
    listen_with_app(&document, "fullscreenchange", |app, _: Event| {
        app.full_screen_changed();
    });
    keep_gestures_from_the_browser(&document);
    release_input_when_leaving(window, &document);
    Ok(())
}

fn listen_to_keyboard(window: &Window) {
    listen_with_app(window, "keydown", |app, event: KeyboardEvent| {
        let code = event.code();
        if prevents_scrolling(&code) {
            event.prevent_default();
        }
        app.input.keyboard.press(&code);
        let game_over = app.game.is_over();
        if let Some(command) = key_command(&code, event.repeat(), event.shift_key(), game_over) {
            app.key_command(command);
        }
    });
    listen_with_app(window, "keyup", |app, event: KeyboardEvent| {
        app.input.keyboard.release(&event.code());
    });
}

fn listen_to_canvas(page: &Page) {
    let canvas = &page.canvas;
    listen_with_app(canvas, "pointerdown", |app, event: PointerEvent| {
        let (x, y) = client_position(&event);
        let position = app.page.client_to_view(x, y);
        if app.press_canvas(event.pointer_id(), position) {
            capture(&app.page.canvas, event.pointer_id());
        }
    });
    listen_with_app(canvas, "pointermove", |app, event: PointerEvent| {
        let (x, y) = client_position(&event);
        let position = app.page.client_to_view(x, y);
        app.move_on_canvas(event.pointer_id(), position);
    });
    for kind in ["pointerup", "pointercancel"] {
        listen_with_app(canvas, kind, |app, event: PointerEvent| {
            app.input.pointer.lift(event.pointer_id());
        });
    }
    listen_with_app(canvas, "click", |app, event: MouseEvent| {
        let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
        let position = app.page.client_to_view(x, y);
        app.click_canvas(position);
    });
}

fn listen_to_custom_colour_input(page: &Page) {
    let Some(input) = &page.custom_colour_input else {
        return;
    };
    listen_with_app(input, "click", |app, _: Event| {
        app.select_paint(PaintId::Custom);
    });
    listen_with_app(input, "input", |app, _: Event| {
        if let Some(colour) = app.page.chosen_custom_colour() {
            app.set_custom_colour(colour);
        }
    });
}

fn listen_to_touch_button(page: &Page) {
    let Some(button) = &page.touch_button else {
        return;
    };
    listen_with_app(button, "pointerdown", |app, event: PointerEvent| {
        event.prevent_default();
        if app.press_touch_button()
            && let Some(button) = &app.page.touch_button
        {
            capture(button, event.pointer_id());
        }
    });
    for kind in POINTER_END_EVENTS {
        listen_with_app(button, kind, |app, _: PointerEvent| {
            app.release_touch_button();
        });
    }
}

fn listen_to_dpad(page: &Page) {
    let Some(dpad) = &page.dpad else {
        return;
    };
    listen_with_app(dpad, "pointerdown", |app, event: PointerEvent| {
        event.prevent_default();
        if app.resume_by_tap() {
            return;
        }
        if let Some(dpad) = &app.page.dpad {
            capture(dpad, event.pointer_id());
        }
        let (x, y) = client_position(&event);
        app.touch_dpad(event.pointer_id(), x, y);
    });
    listen_with_app(dpad, "pointermove", |app, event: PointerEvent| {
        if app.input.touch.is_dpad_pointer(event.pointer_id()) {
            let (x, y) = client_position(&event);
            app.touch_dpad(event.pointer_id(), x, y);
        }
    });
    for kind in POINTER_END_EVENTS {
        listen_with_app(dpad, kind, |app, event: PointerEvent| {
            if app.input.touch.is_dpad_pointer(event.pointer_id()) {
                app.release_dpad();
            }
        });
    }
}

/// The pause and full-screen buttons of the touch controls. They react to clicks,
/// as browsers only enter full screen on those (not when a finger touches down).
fn listen_to_small_buttons(page: &Page) {
    if let Some(button) = &page.pause_button {
        listen_with_app(&button.element, "click", |app, _: Event| {
            app.press_pause_button();
        });
    }
    if let Some(button) = &page.full_screen_button {
        listen_with_app(&button.element, "click", |app, _: Event| {
            crate::full_screen::toggle(&app.window);
        });
    }
}

/// Keeps the browser from zooming, scrolling or opening menus during play.
fn keep_gestures_from_the_browser(document: &Document) {
    let prevent_default = |event: Event| event.prevent_default();
    listen(document, "contextmenu", prevent_default);
    listen(document, "gesturestart", prevent_default);
    let not_passive = AddEventListenerOptions::new();
    not_passive.set_passive(false);
    listen_with(document, "touchmove", prevent_default, &not_passive);
}

/// Releases all input when the page loses focus or is hidden, so nothing stays "held";
/// a hidden page also pauses the game, which stays paused when the page is shown again.
fn release_input_when_leaving(window: &Window, document: &Document) {
    listen_with_app(window, "blur", |app, _: Event| app.release_all_input());
    let hidden_document = document.clone();
    listen(document, "visibilitychange", move |_: Event| {
        if hidden_document.hidden() {
            with_app(App::pause);
        }
    });
}
