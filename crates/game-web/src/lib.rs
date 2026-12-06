//! Browser layer of Anubis MUST Paint the Wall, compiled to WebAssembly.
//!
//! For now it shows the scenery: the room and the view through its windows,
//! with a day that passes every minute. The game itself, input and storage
//! follow (see `docs/adr/0001-rust-wasm.md`).

mod canvas;

use std::cell::RefCell;
use std::rc::Rc;

use game_render::{Scene, Viewport, begin_frame, draw_room, draw_room_lighting};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Window};

use crate::canvas::WebCanvas;

/// How long a day of the preview lasts, in seconds.
const PREVIEW_DAY_LENGTH: f64 = 60.0;
/// Longest time step, so a background tab does not cause a huge jump.
const MAX_TIME_STEP: f64 = 0.05;

struct App {
    window: Window,
    element: HtmlCanvasElement,
    canvas: WebCanvas,
    viewport: Viewport,
    scene: Scene,
    last_frame: Option<f64>,
}

impl App {
    /// The canvas' CSS size comes from the page layout; its pixel size follows it at the device pixel ratio.
    fn resize(&mut self) {
        let pixel_ratio = self.window.device_pixel_ratio();
        let css_width = match self.element.client_width() {
            0 => self
                .window
                .inner_width()
                .ok()
                .and_then(|w| w.as_f64())
                .unwrap_or(0.0),
            width => f64::from(width),
        };
        let css_height = match self.element.client_height() {
            0 => self
                .window
                .inner_height()
                .ok()
                .and_then(|h| h.as_f64())
                .unwrap_or(0.0),
            height => f64::from(height),
        };
        let width = (css_width * pixel_ratio).round() as u32;
        let height = (css_height * pixel_ratio).round() as u32;
        // Assigning the size clears the canvas, even to the same value.
        if self.element.width() != width {
            self.element.set_width(width);
        }
        if self.element.height() != height {
            self.element.set_height(height);
        }
        self.viewport = Viewport::fit(f64::from(width), f64::from(height));
    }

    fn update(&mut self, now: f64) {
        let dt = self.last_frame.map_or(0.0, |last| {
            ((now - last) / 1000.0).clamp(0.0, MAX_TIME_STEP)
        });
        self.last_frame = Some(now);
        self.scene.scene_time += dt;
        self.scene.day_progress = (self.scene.day_progress + dt / PREVIEW_DAY_LENGTH) % 1.0;
    }

    fn draw(&mut self) {
        let width = f64::from(self.element.width());
        let height = f64::from(self.element.height());
        begin_frame(&mut self.canvas, &self.viewport, width, height);
        draw_room(&mut self.canvas, &self.scene, None);
        draw_room_lighting(&mut self.canvas, &self.scene);
    }

    fn frame(&mut self, now: f64) {
        self.update(now);
        self.resize();
        self.draw();
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            f(app);
        }
    });
}

/// Sets the time of day, from 0 (before sunrise) to 1 (deep night); for tools and tests.
#[wasm_bindgen(js_name = setDayProgress)]
pub fn set_day_progress(day_progress: f64) {
    with_app(|app| app.scene.day_progress = day_progress.clamp(0.0, 1.0));
}

/// Sets the time the animations (clouds, birds, flames, …) are at, in seconds; for tools and tests.
#[wasm_bindgen(js_name = setSceneTime)]
pub fn set_scene_time(scene_time: f64) {
    with_app(|app| app.scene.scene_time = scene_time);
}

type FrameCallback = Closure<dyn FnMut(f64)>;

/// Calls `App::frame` on every animation frame.
fn run_main_loop(window: Window) -> Result<(), JsValue> {
    let callback: Rc<RefCell<Option<FrameCallback>>> = Rc::new(RefCell::new(None));
    let next_callback = Rc::clone(&callback);
    let next_window = window.clone();
    *callback.borrow_mut() = Some(Closure::new(move |now: f64| {
        with_app(|app| app.frame(now));
        if let Some(callback) = next_callback.borrow().as_ref() {
            let _ = next_window.request_animation_frame(callback.as_ref().unchecked_ref());
        }
    }));
    if let Some(callback) = callback.borrow().as_ref() {
        window.request_animation_frame(callback.as_ref().unchecked_ref())?;
    }
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let element: HtmlCanvasElement = document
        .get_element_by_id("game")
        .ok_or("no canvas")?
        .dyn_into()?;
    let context: CanvasRenderingContext2d = element
        .get_context("2d")?
        .ok_or("no 2D context")?
        .dyn_into()?;
    let mut app = App {
        window: window.clone(),
        element,
        canvas: WebCanvas::new(context, document),
        viewport: Viewport::fit(game_core::VIEW_WIDTH, game_core::VIEW_HEIGHT),
        scene: Scene {
            day_progress: 0.0,
            scene_time: 0.0,
        },
        last_frame: None,
    };
    app.resize();
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    run_main_loop(window)
}
