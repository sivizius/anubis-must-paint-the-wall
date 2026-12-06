//! The game's [`Canvas`] on the browser's 2D canvas.

use core::fmt::Write;

use game_render::canvas::{ColourStop, GradientShape};
use game_render::{Canvas, Composite, Font, Gradient, LineJoin, Paint, Rgba, RgbaImage, TextAlign};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasGradient, CanvasRenderingContext2d, Document, HtmlCanvasElement, ImageData};

/// The font family of all text; the browser picks the system's.
const FONT_FAMILY: &str = "system-ui,sans-serif";

/// An image uploaded into an off-screen canvas, to draw it with `drawImage`.
struct UploadedImage {
    canvas: HtmlCanvasElement,
    id: u64,
    revision: u64,
}

/// Draws on a `CanvasRenderingContext2d`.
pub struct WebCanvas {
    context: CanvasRenderingContext2d,
    document: Document,
    /// The last image drawn, uploaded again only when it changed (the paint layer).
    uploaded: Option<UploadedImage>,
}

impl WebCanvas {
    pub fn new(context: CanvasRenderingContext2d, document: Document) -> Self {
        Self {
            context,
            document,
            uploaded: None,
        }
    }

    fn gradient(&self, gradient: &Gradient) -> Option<CanvasGradient> {
        let canvas_gradient = match gradient.shape {
            GradientShape::Linear { x0, y0, x1, y1 } => {
                self.context.create_linear_gradient(x0, y0, x1, y1)
            }
            GradientShape::Radial {
                x0,
                y0,
                r0,
                x1,
                y1,
                r1,
            } => self
                .context
                .create_radial_gradient(x0, y0, r0, x1, y1, r1)
                .ok()?,
        };
        for &ColourStop { offset, colour } in &gradient.stops {
            canvas_gradient
                .add_color_stop(offset as f32, &css_colour(colour))
                .ok()?;
        }
        Some(canvas_gradient)
    }

    /// The image in an off-screen canvas, uploading it if it is new or changed.
    fn uploaded(&mut self, image: &RgbaImage) -> Option<&HtmlCanvasElement> {
        let current = self
            .uploaded
            .as_ref()
            .is_some_and(|up| up.id == image.id() && up.revision == image.revision());
        if !current {
            let canvas: HtmlCanvasElement = self
                .document
                .create_element("canvas")
                .ok()?
                .dyn_into()
                .ok()?;
            canvas.set_width(image.width());
            canvas.set_height(image.height());
            let context: CanvasRenderingContext2d =
                canvas.get_context("2d").ok()??.dyn_into().ok()?;
            let data = ImageData::new_with_u8_clamped_array_and_sh(
                Clamped(image.pixels()),
                image.width(),
                image.height(),
            )
            .ok()?;
            context.put_image_data(&data, 0.0, 0.0).ok()?;
            self.uploaded = Some(UploadedImage {
                canvas,
                id: image.id(),
                revision: image.revision(),
            });
        }
        self.uploaded.as_ref().map(|up| &up.canvas)
    }
}

/// A colour as CSS: `#rrggbb` when opaque, else `rgba(r,g,b,a)` with the opacity in thousandths.
fn css_colour(colour: Rgba) -> String {
    let rgb = colour.rgb;
    let thousandths = (colour.alpha.clamp(0.0, 1.0) * 1000.0).round() as u32;
    if thousandths >= 1000 {
        return rgb.to_string();
    }
    let mut css = String::with_capacity(24);
    let _ = write!(
        css,
        "rgba({},{},{},0.{:03})",
        rgb.r, rgb.g, rgb.b, thousandths
    );
    css
}

impl Canvas for WebCanvas {
    fn begin_path(&mut self) {
        self.context.begin_path();
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.context.move_to(x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.context.line_to(x, y);
    }

    fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        self.context.quadratic_curve_to(cx, cy, x, y);
    }

    fn arc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64, anticlockwise: bool) {
        let _ = self
            .context
            .arc_with_anticlockwise(x, y, radius, start, end, anticlockwise);
    }

    fn ellipse(
        &mut self,
        x: f64,
        y: f64,
        radius_x: f64,
        radius_y: f64,
        rotation: f64,
        start: f64,
        end: f64,
        anticlockwise: bool,
    ) {
        let _ = self.context.ellipse_with_anticlockwise(
            x,
            y,
            radius_x,
            radius_y,
            rotation,
            start,
            end,
            anticlockwise,
        );
    }

    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.context.rect(x, y, width, height);
    }

    fn close_path(&mut self) {
        self.context.close_path();
    }

    fn set_fill(&mut self, paint: &Paint) {
        match paint {
            Paint::Colour(colour) => self.context.set_fill_style_str(&css_colour(*colour)),
            Paint::Gradient(gradient) => {
                if let Some(gradient) = self.gradient(gradient) {
                    self.context.set_fill_style_canvas_gradient(&gradient);
                }
            }
        }
    }

    fn set_stroke(&mut self, paint: &Paint) {
        match paint {
            Paint::Colour(colour) => self.context.set_stroke_style_str(&css_colour(*colour)),
            Paint::Gradient(gradient) => {
                if let Some(gradient) = self.gradient(gradient) {
                    self.context.set_stroke_style_canvas_gradient(&gradient);
                }
            }
        }
    }

    fn set_line_width(&mut self, width: f64) {
        self.context.set_line_width(width);
    }

    fn set_line_join(&mut self, join: LineJoin) {
        self.context.set_line_join(match join {
            LineJoin::Miter => "miter",
            LineJoin::Round => "round",
            LineJoin::Bevel => "bevel",
        });
    }

    fn fill(&mut self) {
        self.context.fill();
    }

    fn stroke(&mut self) {
        self.context.stroke();
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.context.fill_rect(x, y, width, height);
    }

    fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.context.stroke_rect(x, y, width, height);
    }

    fn clip(&mut self) {
        self.context.clip();
    }

    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        let _ = self.context.set_transform(a, b, c, d, e, f);
    }

    fn translate(&mut self, x: f64, y: f64) {
        let _ = self.context.translate(x, y);
    }

    fn rotate(&mut self, angle: f64) {
        let _ = self.context.rotate(angle);
    }

    fn scale(&mut self, x: f64, y: f64) {
        let _ = self.context.scale(x, y);
    }

    fn save(&mut self) {
        self.context.save();
    }

    fn restore(&mut self) {
        self.context.restore();
    }

    fn set_global_alpha(&mut self, alpha: f64) {
        self.context.set_global_alpha(alpha);
    }

    fn set_composite(&mut self, composite: Composite) {
        let _ = self
            .context
            .set_global_composite_operation(match composite {
                Composite::SourceOver => "source-over",
                Composite::Lighter => "lighter",
            });
    }

    fn set_font(&mut self, font: Font) {
        let weight = if font.bold { "bold " } else { "" };
        self.context
            .set_font(&format!("{weight}{}px {FONT_FAMILY}", font.size));
    }

    fn set_text_align(&mut self, align: TextAlign) {
        self.context.set_text_align(match align {
            TextAlign::Left => "left",
            TextAlign::Centre => "center",
            TextAlign::Right => "right",
        });
    }

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        let _ = self.context.fill_text(text, x, y);
    }

    fn stroke_text(&mut self, text: &str, x: f64, y: f64) {
        let _ = self.context.stroke_text(text, x, y);
    }

    fn draw_image(&mut self, image: &RgbaImage, x: f64, y: f64) {
        let context = self.context.clone();
        if let Some(canvas) = self.uploaded(image) {
            let _ = context.draw_image_with_html_canvas_element(canvas, x, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::Rgb;

    #[test]
    fn css_colours() {
        let teal = Rgb::hex("#14b8a6");
        assert_eq!(css_colour(Rgba::opaque(teal)), "#14b8a6");
        assert_eq!(css_colour(Rgba::new(teal, 0.45)), "rgba(20,184,166,0.450)");
        assert_eq!(css_colour(Rgba::new(teal, 0.0)), "rgba(20,184,166,0.000)");
        assert_eq!(
            css_colour(Rgba::new(teal, 0.0004)),
            "rgba(20,184,166,0.000)"
        );
        assert_eq!(css_colour(Rgba::new(teal, 0.9996)), "#14b8a6");
    }
}
