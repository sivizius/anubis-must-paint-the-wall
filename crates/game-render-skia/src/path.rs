//! The canvas' current path, built like the browser builds it: every point is
//! transformed when it is added, so the path is kept in pixels. Arcs and
//! ellipses become cubic Béziers.

use core::f64::consts::{FRAC_PI_2, TAU};

use tiny_skia::{Path, PathBuilder, Transform};

/// The largest angle one cubic Bézier stands in for; a quarter circle is
/// approximated to within 0.03 % of the radius.
const MAX_SEGMENT_ANGLE: f64 = FRAC_PI_2;

/// An ellipse: its centre, radii and rotation, in the coordinates of the canvas' transform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EllipseArc {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start: f64,
    pub end: f64,
    pub anticlockwise: bool,
}

impl EllipseArc {
    /// The point at `angle` on the ellipse, before the canvas' transform.
    fn point_at(&self, angle: f64) -> (f64, f64) {
        self.map(angle.cos(), angle.sin())
    }

    /// Maps a point of the unit circle onto the ellipse.
    fn map(&self, unit_x: f64, unit_y: f64) -> (f64, f64) {
        let (sin, cos) = self.rotation.sin_cos();
        let x = unit_x * self.radius_x;
        let y = unit_y * self.radius_y;
        (self.x + x * cos - y * sin, self.y + x * sin + y * cos)
    }

    /// The signed angle the arc sweeps, as the canvas specification defines it:
    /// a full turn at most, positive for clockwise.
    fn sweep(&self) -> f64 {
        if !self.anticlockwise && self.end - self.start >= TAU {
            TAU
        } else if self.anticlockwise && self.start - self.end >= TAU {
            -TAU
        } else if self.anticlockwise {
            -(self.start - self.end).rem_euclid(TAU)
        } else {
            (self.end - self.start).rem_euclid(TAU)
        }
    }
}

/// The path being built, in pixels.
#[derive(Clone, Debug, Default)]
pub struct CanvasPath {
    builder: PathBuilder,
    /// Whether there is a current point, so `line_to` draws a line and arcs connect.
    has_current_point: bool,
}

impl CanvasPath {
    pub fn clear(&mut self) {
        self.builder.clear();
        self.has_current_point = false;
    }

    /// The finished path, or `None` if it is empty.
    pub fn to_path(&self) -> Option<Path> {
        self.builder.clone().finish()
    }

    pub fn move_to(&mut self, transform: &Transform, x: f64, y: f64) {
        let (x, y) = apply(transform, x, y);
        self.builder.move_to(x, y);
        self.has_current_point = true;
    }

    /// A line from the current point; without one, it only moves there (like the browser).
    pub fn line_to(&mut self, transform: &Transform, x: f64, y: f64) {
        if !self.has_current_point {
            self.move_to(transform, x, y);
            return;
        }
        let (x, y) = apply(transform, x, y);
        self.builder.line_to(x, y);
    }

    pub fn quadratic_curve_to(&mut self, transform: &Transform, cx: f64, cy: f64, x: f64, y: f64) {
        if !self.has_current_point {
            self.move_to(transform, cx, cy);
        }
        let (cx, cy) = apply(transform, cx, cy);
        let (x, y) = apply(transform, x, y);
        self.builder.quad_to(cx, cy, x, y);
    }

    /// An arc of an ellipse, joined to the current point by a straight line.
    pub fn ellipse(&mut self, transform: &Transform, arc: &EllipseArc) {
        let (start_x, start_y) = arc.point_at(arc.start);
        self.line_to(transform, start_x, start_y);
        let sweep = arc.sweep();
        let segments = (sweep.abs() / MAX_SEGMENT_ANGLE).ceil().max(1.0);
        let step = sweep / segments;
        for segment in 0..segments as u32 {
            let from = arc.start + f64::from(segment) * step;
            self.arc_segment(transform, arc, from, step);
        }
    }

    /// One cubic Bézier along the ellipse from angle `from` over `step`.
    fn arc_segment(&mut self, transform: &Transform, arc: &EllipseArc, from: f64, step: f64) {
        let to = from + step;
        // The control points' distance along the tangents, on the unit circle.
        let handle = 4.0 / 3.0 * (step / 4.0).tan();
        let (from_sin, from_cos) = from.sin_cos();
        let (to_sin, to_cos) = to.sin_cos();
        let first = arc.map(from_cos - handle * from_sin, from_sin + handle * from_cos);
        let second = arc.map(to_cos + handle * to_sin, to_sin - handle * to_cos);
        let end = arc.map(to_cos, to_sin);
        let (x1, y1) = apply(transform, first.0, first.1);
        let (x2, y2) = apply(transform, second.0, second.1);
        let (x, y) = apply(transform, end.0, end.1);
        self.builder.cubic_to(x1, y1, x2, y2, x, y);
    }

    /// A closed rectangle; afterwards, a new subpath starts at its corner.
    pub fn rect(&mut self, transform: &Transform, x: f64, y: f64, width: f64, height: f64) {
        self.move_to(transform, x, y);
        self.line_to(transform, x + width, y);
        self.line_to(transform, x + width, y + height);
        self.line_to(transform, x, y + height);
        self.close();
        self.move_to(transform, x, y);
    }

    pub fn close(&mut self) {
        self.builder.close();
    }
}

/// A rectangle as a path in pixels, for `fill_rect` and `stroke_rect`.
pub fn rect_path(transform: &Transform, x: f64, y: f64, width: f64, height: f64) -> Option<Path> {
    let mut path = CanvasPath::default();
    path.rect(transform, x, y, width, height);
    path.to_path()
}

/// A point under the transform, in the precision tiny-skia works in.
fn apply(transform: &Transform, x: f64, y: f64) -> (f32, f32) {
    let mut point = tiny_skia::Point::from_xy(x as f32, y as f32);
    transform.map_point(&mut point);
    (point.x, point.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f64::consts::PI;

    fn circle(start: f64, end: f64, anticlockwise: bool) -> EllipseArc {
        EllipseArc {
            x: 0.0,
            y: 0.0,
            radius_x: 1.0,
            radius_y: 1.0,
            rotation: 0.0,
            start,
            end,
            anticlockwise,
        }
    }

    #[test]
    fn sweeps_like_the_canvas() {
        assert_eq!(circle(0.0, TAU, false).sweep(), TAU);
        assert_eq!(circle(0.0, 3.0 * TAU, false).sweep(), TAU);
        assert_eq!(circle(0.0, PI, true).sweep(), -PI);
        assert_eq!(circle(PI, 0.0, false).sweep(), PI);
        assert_eq!(circle(TAU, 0.0, true).sweep(), -TAU);
        assert_eq!(circle(1.0, 1.0, false).sweep(), 0.0);
    }

    #[test]
    fn a_circle_stays_on_its_radius() {
        let mut path = CanvasPath::default();
        let transform = Transform::from_translate(100.0, 50.0);
        path.ellipse(&transform, &circle(0.0, TAU, false));
        let bounds = path.to_path().unwrap().bounds();
        assert!((bounds.left() - 99.0).abs() < 1e-3, "{bounds:?}");
        assert!((bounds.right() - 101.0).abs() < 1e-3, "{bounds:?}");
        assert!((bounds.top() - 49.0).abs() < 1e-3, "{bounds:?}");
    }

    #[test]
    fn rotated_ellipses() {
        let mut path = CanvasPath::default();
        let ellipse = EllipseArc {
            radius_x: 10.0,
            radius_y: 2.0,
            rotation: FRAC_PI_2,
            ..circle(0.0, TAU, false)
        };
        path.ellipse(&Transform::identity(), &ellipse);
        let bounds = path.to_path().unwrap().bounds();
        assert!((bounds.height() - 20.0).abs() < 1e-3, "{bounds:?}");
        assert!((bounds.width() - 4.0).abs() < 1e-3, "{bounds:?}");
    }

    #[test]
    fn arcs_connect_to_the_current_point() {
        let mut path = CanvasPath::default();
        let transform = Transform::identity();
        path.move_to(&transform, -5.0, 0.0);
        path.ellipse(&transform, &circle(0.0, PI, false));
        let bounds = path.to_path().unwrap().bounds();
        assert!((bounds.left() + 5.0).abs() < 1e-3);
        assert!(
            (bounds.bottom() - 1.0).abs() < 1e-3,
            "clockwise is downwards"
        );
    }

    #[test]
    fn a_line_without_a_current_point_only_moves() {
        let mut path = CanvasPath::default();
        let transform = Transform::identity();
        path.line_to(&transform, 3.0, 4.0);
        path.line_to(&transform, 6.0, 8.0);
        let bounds = path.to_path().unwrap().bounds();
        assert_eq!((bounds.left(), bounds.top()), (3.0, 4.0));
    }
}
