//! A canvas for tests: records what is drawn where, with which paint and clip.

use game_core::layout::Rect;

use crate::canvas::{Canvas, Composite, Font, LineJoin, Paint, Rgba, TextAlign};
use crate::image::RgbaImage;

/// What kind of drawing operation was recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Fill,
    Stroke,
    FillRect,
    StrokeRect,
    Image,
    Text,
}

/// A recorded drawing operation, in view coordinates.
#[derive(Clone, Debug)]
pub struct Draw {
    pub kind: DrawKind,
    /// Bounding box of the drawn geometry (curves by their control points, strokes without their width).
    pub bounds: Rect,
    /// Circles in the path (`arc`, centre and radius).
    pub circles: Vec<(f64, f64, f64)>,
    pub paint: Paint,
    /// Bounding box of the clip in effect, if any.
    pub clip: Option<Rect>,
    pub alpha: f64,
    pub composite: Composite,
    /// The text drawn, for text.
    pub text: Option<String>,
}

/// An affine transform `[a c e; b d f]`.
#[derive(Clone, Copy, Debug)]
struct Transform([f64; 6]);

impl Transform {
    const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn then(self, [a2, b2, c2, d2, e2, f2]: [f64; 6]) -> Self {
        let [a, b, c, d, e, f] = self.0;
        Self([
            a * a2 + c * b2,
            b * a2 + d * b2,
            a * c2 + c * d2,
            b * c2 + d * d2,
            a * e2 + c * f2 + e,
            b * e2 + d * f2 + f,
        ])
    }

    fn apply(self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
}

#[derive(Clone, Debug)]
struct State {
    transform: Transform,
    fill: Paint,
    stroke: Paint,
    clip: Option<Rect>,
    alpha: f64,
    composite: Composite,
}

#[derive(Debug)]
pub struct MockCanvas {
    pub draws: Vec<Draw>,
    /// Deepest nesting of `save`, and whether every `restore` had its `save`.
    pub max_saved: usize,
    pub unbalanced_restore: bool,
    state: State,
    saved: Vec<State>,
    path_points: Vec<(f64, f64)>,
    path_circles: Vec<(f64, f64, f64)>,
}

fn bounds_of(points: &[(f64, f64)]) -> Rect {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &(x, y) in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    Rect::new(
        x,
        y,
        (a.right().min(b.right()) - x).max(0.0),
        (a.bottom().min(b.bottom()) - y).max(0.0),
    )
}

impl MockCanvas {
    pub fn new() -> Self {
        let black = Paint::Colour(Rgba::opaque(game_core::Rgb::new(0, 0, 0)));
        Self {
            draws: Vec::new(),
            max_saved: 0,
            unbalanced_restore: false,
            state: State {
                transform: Transform::IDENTITY,
                fill: black.clone(),
                stroke: black,
                clip: None,
                alpha: 1.0,
                composite: Composite::SourceOver,
            },
            saved: Vec::new(),
            path_points: Vec::new(),
            path_circles: Vec::new(),
        }
    }

    pub fn saved_states(&self) -> usize {
        self.saved.len()
    }

    fn add_point(&mut self, x: f64, y: f64) {
        let point = self.state.transform.apply(x, y);
        self.path_points.push(point);
    }

    fn add_box(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.add_point(x, y);
        self.add_point(x + width, y);
        self.add_point(x, y + height);
        self.add_point(x + width, y + height);
    }

    fn record(&mut self, kind: DrawKind, points: &[(f64, f64)]) {
        let paint = match kind {
            DrawKind::Stroke | DrawKind::StrokeRect => self.state.stroke.clone(),
            _ => self.state.fill.clone(),
        };
        let circles = match kind {
            DrawKind::Fill | DrawKind::Stroke => self.path_circles.clone(),
            _ => Vec::new(),
        };
        self.draws.push(Draw {
            kind,
            bounds: bounds_of(points),
            circles,
            paint,
            clip: self.state.clip,
            alpha: self.state.alpha,
            composite: self.state.composite,
            text: None,
        });
    }

    fn record_box(&mut self, kind: DrawKind, x: f64, y: f64, width: f64, height: f64) {
        let t = self.state.transform;
        let corners = [
            t.apply(x, y),
            t.apply(x + width, y),
            t.apply(x, y + height),
            t.apply(x + width, y + height),
        ];
        self.record(kind, &corners);
    }

    fn record_text(&mut self, text: &str, x: f64, y: f64) {
        self.record_box(DrawKind::Text, x, y, 0.0, 0.0);
        if let Some(draw) = self.draws.last_mut() {
            draw.text = Some(text.into());
        }
    }

    /// All texts drawn, in order.
    pub fn texts(&self) -> Vec<&str> {
        self.draws
            .iter()
            .filter_map(|draw| draw.text.as_deref())
            .collect()
    }

    fn record_path(&mut self, kind: DrawKind) {
        let points = self.path_points.clone();
        self.record(kind, &points);
    }
}

impl Canvas for MockCanvas {
    fn begin_path(&mut self) {
        self.path_points.clear();
        self.path_circles.clear();
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.add_point(x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.add_point(x, y);
    }

    fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        self.add_point(cx, cy);
        self.add_point(x, y);
    }

    fn arc(&mut self, x: f64, y: f64, radius: f64, _start: f64, _end: f64, _anticlockwise: bool) {
        let (cx, cy) = self.state.transform.apply(x, y);
        self.path_circles.push((cx, cy, radius));
        self.add_box(x - radius, y - radius, radius * 2.0, radius * 2.0);
    }

    fn ellipse(
        &mut self,
        x: f64,
        y: f64,
        radius_x: f64,
        radius_y: f64,
        _rotation: f64,
        _start: f64,
        _end: f64,
        _anticlockwise: bool,
    ) {
        let radius = radius_x.max(radius_y);
        self.add_box(x - radius, y - radius, radius * 2.0, radius * 2.0);
    }

    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.add_box(x, y, width, height);
    }

    fn close_path(&mut self) {}

    fn set_fill(&mut self, paint: &Paint) {
        self.state.fill = paint.clone();
    }

    fn set_stroke(&mut self, paint: &Paint) {
        self.state.stroke = paint.clone();
    }

    fn set_line_width(&mut self, _width: f64) {}

    fn set_line_join(&mut self, _join: LineJoin) {}

    fn fill(&mut self) {
        self.record_path(DrawKind::Fill);
    }

    fn stroke(&mut self) {
        self.record_path(DrawKind::Stroke);
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.record_box(DrawKind::FillRect, x, y, width, height);
    }

    fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.record_box(DrawKind::StrokeRect, x, y, width, height);
    }

    fn clip(&mut self) {
        let path = bounds_of(&self.path_points);
        self.state.clip = Some(match self.state.clip {
            Some(clip) => intersect(clip, path),
            None => path,
        });
    }

    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.state.transform = Transform([a, b, c, d, e, f]);
    }

    fn translate(&mut self, x: f64, y: f64) {
        self.state.transform = self.state.transform.then([1.0, 0.0, 0.0, 1.0, x, y]);
    }

    fn rotate(&mut self, angle: f64) {
        let (sin, cos) = angle.sin_cos();
        self.state.transform = self.state.transform.then([cos, sin, -sin, cos, 0.0, 0.0]);
    }

    fn scale(&mut self, x: f64, y: f64) {
        self.state.transform = self.state.transform.then([x, 0.0, 0.0, y, 0.0, 0.0]);
    }

    fn save(&mut self) {
        self.saved.push(self.state.clone());
        self.max_saved = self.max_saved.max(self.saved.len());
    }

    fn restore(&mut self) {
        match self.saved.pop() {
            Some(state) => self.state = state,
            None => self.unbalanced_restore = true,
        }
    }

    fn set_global_alpha(&mut self, alpha: f64) {
        self.state.alpha = alpha;
    }

    fn set_composite(&mut self, composite: Composite) {
        self.state.composite = composite;
    }

    fn set_font(&mut self, _font: Font) {}

    fn set_text_align(&mut self, _align: TextAlign) {}

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        self.record_text(text, x, y);
    }

    fn stroke_text(&mut self, text: &str, x: f64, y: f64) {
        self.record_text(text, x, y);
    }

    fn draw_image(&mut self, image: &RgbaImage, x: f64, y: f64) {
        self.record_box(
            DrawKind::Image,
            x,
            y,
            f64::from(image.width()),
            f64::from(image.height()),
        );
    }
}
