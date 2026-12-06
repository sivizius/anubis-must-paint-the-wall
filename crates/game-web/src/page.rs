//! The page around the game: the canvas and its size, the colour picker over
//! the custom paint swatch, the on-screen touch controls (with the buttons for
//! pausing and full screen), and the service worker.

use game_core::layout::{Rect, paint_swatch_hit_rect};
use game_core::{PaintId, Rgb};
use game_render::Viewport;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlCanvasElement, HtmlElement, HtmlInputElement, Window};

use crate::input::Directions;
use crate::input::pointer::{ClientRect, client_to_view};
use crate::input::touch_controls::dpad_directions;

/// Element ids and classes, shared with `www/index.html` and `style.css`.
const CANVAS_ID: &str = "game";
const CUSTOM_COLOUR_INPUT_ID: &str = "custom-color";
const TOUCH_BUTTON_ID: &str = "btn-paint";
const DPAD_ID: &str = "dpad";
const PAUSE_BUTTON_ID: &str = "btn-pause";
const FULL_SCREEN_BUTTON_ID: &str = "btn-full-screen";
/// The class of a small touch button that is switched on (paused, or in full screen).
const ON_CLASS: &str = "on";
const ARIA_LABEL: &str = "aria-label";
const DISABLED_ATTRIBUTE: &str = "disabled";
const DPAD_ARROW_SELECTOR: &str = ".dpad-arrow";
const DPAD_DIRECTION_ATTRIBUTE: &str = "data-dir";
/// The class of a touch control that is held.
const ACTIVE_CLASS: &str = "active";
/// The service worker for playing offline.
const SERVICE_WORKER_URL: &str = "sw.js";

/// Where the colour picker goes, in CSS pixels relative to the canvas: over the
/// custom paint's swatch, for a canvas with `css_per_canvas_pixel`.
pub fn custom_swatch_css_rect(viewport: &Viewport, css_per_canvas_pixel: f64) -> Rect {
    let swatch = paint_swatch_hit_rect(PaintId::Custom.index());
    let to_css = |view: f64, offset: f64| (offset + view * viewport.scale) * css_per_canvas_pixel;
    let left = to_css(swatch.x, viewport.offset_x);
    let top = to_css(swatch.y, viewport.offset_y);
    Rect::new(
        left,
        top,
        to_css(swatch.right(), viewport.offset_x) - left,
        to_css(swatch.bottom(), viewport.offset_y) - top,
    )
}

/// A small touch button with two states, and how they are labelled for screen readers.
pub struct SwitchButton {
    pub element: HtmlElement,
    labels: [&'static str; 2],
    /// The state shown, once it was shown: (on, enabled).
    shown: Option<(bool, bool)>,
}

impl SwitchButton {
    fn find(
        document: &Document,
        id: &str,
        off_label: &'static str,
        on_label: &'static str,
    ) -> Option<Self> {
        Some(Self {
            element: element_by_id(document, id)?,
            labels: [off_label, on_label],
            shown: None,
        })
    }

    /// Shows the button as switched on or off, and whether it can be pressed.
    fn show(&mut self, on: bool, enabled: bool) {
        if self.shown == Some((on, enabled)) {
            return;
        }
        self.shown = Some((on, enabled));
        let _ = self.element.class_list().toggle_with_force(ON_CLASS, on);
        let _ = self
            .element
            .set_attribute(ARIA_LABEL, self.labels[usize::from(on)]);
        let _ = self
            .element
            .toggle_attribute_with_force(DISABLED_ATTRIBUTE, !enabled);
    }
}

/// An arrow of the d-pad, and the direction it shows.
struct DpadArrow {
    element: Element,
    direction: String,
}

/// The elements of the page the game uses.
pub struct Page {
    window: Window,
    pub canvas: HtmlCanvasElement,
    /// Maps view coordinates to canvas pixels.
    pub viewport: Viewport,
    /// The canvas' CSS size the colour picker was last placed for.
    placed_for: Option<(i32, i32, u32, u32)>,
    pub custom_colour_input: Option<HtmlInputElement>,
    pub touch_button: Option<HtmlElement>,
    pub dpad: Option<HtmlElement>,
    dpad_arrows: Vec<DpadArrow>,
    /// Pauses and continues the game.
    pub pause_button: Option<SwitchButton>,
    /// Enters and leaves full screen; hidden where it is not offered.
    pub full_screen_button: Option<SwitchButton>,
}

fn element_by_id<T: JsCast>(document: &Document, id: &str) -> Option<T> {
    document.get_element_by_id(id)?.dyn_into().ok()
}

fn dpad_arrows(dpad: &HtmlElement) -> Vec<DpadArrow> {
    let Ok(arrows) = dpad.query_selector_all(DPAD_ARROW_SELECTOR) else {
        return Vec::new();
    };
    (0..arrows.length())
        .filter_map(|index| arrows.item(index)?.dyn_into::<Element>().ok())
        .filter_map(|element| {
            let direction = element.get_attribute(DPAD_DIRECTION_ATTRIBUTE)?;
            Some(DpadArrow { element, direction })
        })
        .collect()
}

impl Page {
    /// Finds the elements; only the canvas is required.
    pub fn find(window: &Window) -> Result<Self, JsValue> {
        let document = window.document().ok_or("no document")?;
        let canvas = element_by_id(&document, CANVAS_ID).ok_or("no canvas")?;
        let dpad: Option<HtmlElement> = element_by_id(&document, DPAD_ID);
        let mut page = Self {
            window: window.clone(),
            canvas,
            viewport: Viewport::fit(game_core::VIEW_WIDTH, game_core::VIEW_HEIGHT),
            placed_for: None,
            custom_colour_input: element_by_id(&document, CUSTOM_COLOUR_INPUT_ID),
            touch_button: element_by_id(&document, TOUCH_BUTTON_ID),
            dpad_arrows: dpad.as_ref().map(dpad_arrows).unwrap_or_default(),
            dpad,
            pause_button: SwitchButton::find(&document, PAUSE_BUTTON_ID, "Pause", "Continue"),
            full_screen_button: SwitchButton::find(
                &document,
                FULL_SCREEN_BUTTON_ID,
                "Full screen",
                "Leave full screen",
            ),
        };
        page.resize();
        Ok(page)
    }

    /// The canvas' CSS size, or the window's while the canvas is not laid out.
    fn css_size(&self) -> (f64, f64) {
        let window_size = |size: Result<JsValue, JsValue>| {
            size.ok().and_then(|size| size.as_f64()).unwrap_or(0.0)
        };
        let width = match self.canvas.client_width() {
            0 => window_size(self.window.inner_width()),
            width => f64::from(width),
        };
        let height = match self.canvas.client_height() {
            0 => window_size(self.window.inner_height()),
            height => f64::from(height),
        };
        (width, height)
    }

    /// The canvas' CSS size comes from the page layout (which leaves room for the
    /// touch controls); its pixel size follows it at the device pixel ratio.
    pub fn resize(&mut self) {
        let pixel_ratio = self.window.device_pixel_ratio();
        let (css_width, css_height) = self.css_size();
        let width = (css_width * pixel_ratio).round() as u32;
        let height = (css_height * pixel_ratio).round() as u32;
        // Assigning the size clears the canvas, even to the same value.
        if self.canvas.width() != width {
            self.canvas.set_width(width);
        }
        if self.canvas.height() != height {
            self.canvas.set_height(height);
        }
        self.viewport = Viewport::fit(f64::from(width), f64::from(height));
        let layout = (
            self.canvas.client_width(),
            self.canvas.client_height(),
            width,
            height,
        );
        if self.placed_for != Some(layout) {
            self.placed_for = Some(layout);
            self.place_custom_colour_input();
        }
    }

    /// The canvas' size in pixels.
    pub fn canvas_size(&self) -> (f64, f64) {
        (
            f64::from(self.canvas.width()),
            f64::from(self.canvas.height()),
        )
    }

    /// Puts the invisible colour picker over the custom paint swatch, so tapping the swatch
    /// opens it directly (browsers don't reliably open pickers from script, especially on phones).
    fn place_custom_colour_input(&self) {
        let Some(input) = &self.custom_colour_input else {
            return;
        };
        if self.canvas.width() == 0 {
            return;
        }
        let css_per_canvas_pixel =
            f64::from(self.canvas.client_width()) / f64::from(self.canvas.width());
        let rect = custom_swatch_css_rect(&self.viewport, css_per_canvas_pixel);
        let style = input.style();
        for (property, value) in [
            ("left", rect.x),
            ("top", rect.y),
            ("width", rect.width),
            ("height", rect.height),
        ] {
            let _ = style.set_property(property, &format!("{value}px"));
        }
    }

    /// Shows `colour` in the colour picker.
    pub fn show_custom_colour(&self, colour: Rgb) {
        if let Some(input) = &self.custom_colour_input {
            input.set_value(&colour.to_string());
        }
    }

    /// The colour chosen in the colour picker, if it is a valid one.
    pub fn chosen_custom_colour(&self) -> Option<Rgb> {
        Rgb::parse(&self.custom_colour_input.as_ref()?.value())
    }

    /// Converts a position in CSS pixels to view coordinates.
    pub fn client_to_view(&self, client_x: f64, client_y: f64) -> (f64, f64) {
        let bounds = self.canvas.get_bounding_client_rect();
        let rect = ClientRect {
            left: bounds.left(),
            top: bounds.top(),
            width: bounds.width(),
            height: bounds.height(),
        };
        let (width, height) = self.canvas_size();
        client_to_view((client_x, client_y), &rect, width, height, &self.viewport)
    }

    /// The directions held by a finger at a position in CSS pixels on the d-pad.
    pub fn dpad_directions_at(&self, client_x: f64, client_y: f64) -> Directions {
        let Some(dpad) = &self.dpad else {
            return Directions::default();
        };
        let rect = dpad.get_bounding_client_rect();
        let dx = client_x - (rect.left() + rect.width() / 2.0);
        let dy = client_y - (rect.top() + rect.height() / 2.0);
        dpad_directions(dx, dy, rect.width())
    }

    /// Highlights the d-pad's arrows that are held.
    pub fn show_dpad(&self, directions: Directions) {
        for arrow in &self.dpad_arrows {
            let held = match arrow.direction.as_str() {
                "left" => directions.left,
                "right" => directions.right,
                "up" => directions.up,
                "down" => directions.down,
                _ => false,
            };
            let _ = arrow
                .element
                .class_list()
                .toggle_with_force(ACTIVE_CLASS, held);
        }
    }

    /// Shows whether the game is paused on the pause button; it can't be pressed once the game is over.
    pub fn show_paused(&mut self, paused: bool, game_over: bool) {
        if let Some(button) = &mut self.pause_button {
            button.show(paused, !game_over);
        }
    }

    /// Shows the full-screen button where full screen is `offered`, and whether it is `active`.
    pub fn show_full_screen(&mut self, offered: bool, active: bool) {
        if let Some(button) = &mut self.full_screen_button {
            button.element.set_hidden(!offered);
            button.show(active, true);
        }
    }

    /// Shows whether the action button is held.
    pub fn show_touch_button(&self, held: bool) {
        if let Some(button) = &self.touch_button {
            let _ = button.class_list().toggle_with_force(ACTIVE_CLASS, held);
        }
    }
}

/// Registers the service worker for playing offline. It needs http(s); without
/// one the game still works, just not offline.
pub fn register_service_worker(window: &Window) {
    let is_http = window
        .location()
        .protocol()
        .is_ok_and(|protocol| protocol.starts_with("http"));
    let navigator = window.navigator();
    let has_service_workers =
        js_sys::Reflect::has(&navigator, &"serviceWorker".into()).unwrap_or(false);
    if !is_http || !has_service_workers {
        return;
    }
    let ignore_failure = Closure::<dyn FnMut(JsValue)>::new(|_| {});
    let _ = navigator
        .service_worker()
        .register(SERVICE_WORKER_URL)
        .catch(&ignore_failure);
    ignore_failure.forget();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colour_picker_covers_the_custom_swatch() {
        // 1600 × 900 pixels shown at 800 × 450 CSS pixels.
        let viewport = Viewport::fit(1600.0, 900.0);
        let rect = custom_swatch_css_rect(&viewport, 0.5);
        let swatch = paint_swatch_hit_rect(PaintId::Custom.index());
        assert_eq!(rect, swatch);
    }

    #[test]
    fn the_colour_picker_follows_the_letterbox() {
        let viewport = Viewport::fit(800.0, 650.0); // 100 pixels above and below the view
        let rect = custom_swatch_css_rect(&viewport, 1.0);
        let swatch = paint_swatch_hit_rect(PaintId::Custom.index());
        assert_eq!((rect.x, rect.y), (swatch.x, swatch.y + 100.0));
        assert_eq!(rect.height, swatch.height);
    }
}
