//! Small drawing helpers on top of the canvas, shared by all drawing code.

use core::f64::consts::TAU;

use game_core::Rgb;
use game_core::paint::Paint as WallPaint;

use crate::canvas::{Canvas, Gradient, Paint, Rgba};

/// A corner of a triangle.
pub type Point = (f64, f64);

pub fn fill_circle(canvas: &mut dyn Canvas, x: f64, y: f64, radius: f64) {
    canvas.begin_path();
    canvas.arc(x, y, radius, 0.0, TAU, false);
    canvas.fill();
}

/// Starts a new path with the ellipse around `(x, y)`.
pub fn ellipse_path(canvas: &mut dyn Canvas, x: f64, y: f64, radius_x: f64, radius_y: f64) {
    canvas.begin_path();
    canvas.ellipse(x, y, radius_x, radius_y, 0.0, 0.0, TAU, false);
}

pub fn fill_ellipse(canvas: &mut dyn Canvas, x: f64, y: f64, radius_x: f64, radius_y: f64) {
    ellipse_path(canvas, x, y, radius_x, radius_y);
    canvas.fill();
}

pub fn stroke_ellipse(canvas: &mut dyn Canvas, x: f64, y: f64, radius_x: f64, radius_y: f64) {
    ellipse_path(canvas, x, y, radius_x, radius_y);
    canvas.stroke();
}

/// Fills all given triangles as one path.
pub fn fill_triangles(canvas: &mut dyn Canvas, triangles: &[[Point; 3]]) {
    canvas.begin_path();
    for [a, b, c] in triangles {
        canvas.move_to(a.0, a.1);
        canvas.line_to(b.0, b.1);
        canvas.line_to(c.0, c.1);
    }
    canvas.fill();
}

pub fn stroke_line(canvas: &mut dyn Canvas, x0: f64, y0: f64, x1: f64, y1: f64) {
    canvas.begin_path();
    canvas.move_to(x0, y0);
    canvas.line_to(x1, y1);
    canvas.stroke();
}

/// A soft round glow of `colour` around `(x, y)`, fading out at `radius`.
pub fn draw_glow(canvas: &mut dyn Canvas, x: f64, y: f64, radius: f64, colour: Rgb, alpha: f64) {
    let glow = Gradient::radial(x, y, radius)
        .stop(0.0, Rgba::new(colour, alpha))
        .stop(1.0, Rgba::new(colour, 0.0));
    canvas.set_fill(&glow.into());
    canvas.fill_rect(x - radius, y - radius, radius * 2.0, radius * 2.0);
}

/// Rounds an opacity to thousandths, as the JavaScript version writes them (`toFixed(3)`).
pub fn round_alpha(alpha: f64) -> f64 {
    (alpha * 1000.0).round() / 1000.0
}

/// How a paint for the wall is shown along the line `(x0, y0)` → `(x1, y1)`:
/// in its colour, or with its stripes as hard-edged bands of a gradient.
pub fn wall_paint_style(paint: WallPaint, x0: f64, y0: f64, x1: f64, y1: f64) -> Paint {
    match paint {
        WallPaint::Solid(colour) => colour.into(),
        WallPaint::Stripes(stripes) => {
            let count = stripes.len() as f64;
            let mut gradient = Gradient::linear(x0, y0, x1, y1);
            for (i, &colour) in stripes.iter().enumerate() {
                gradient = gradient
                    .stop(i as f64 / count, colour)
                    .stop((i + 1) as f64 / count, colour);
            }
            gradient.into()
        }
    }
}
