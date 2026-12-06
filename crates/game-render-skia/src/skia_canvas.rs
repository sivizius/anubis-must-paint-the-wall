//! The game's [`Canvas`] on a tiny-skia [`Pixmap`].

use std::sync::Arc;

use game_core::Rgb;
use game_render::{Canvas, Composite, Font, LineJoin, Paint, RgbaImage, TextAlign};
use tiny_skia::{
    BlendMode, FillRule, FilterQuality, Mask, Path, Pixmap, PixmapPaint, Point, Rect, Stroke,
    Transform,
};

use crate::blend::Blend;
use crate::image::{Placement, SourceImage, draw_scaled};
use crate::paint::{colour_of, shader};
use crate::path::{CanvasPath, EllipseArc, rect_path};
use crate::rect;
use crate::text::Fonts;

/// The browser's miter limit for sharp corners.
const MITER_LIMIT: f32 = 10.0;

/// The canvas' initial font, as in the browser ("10px sans-serif").
const DEFAULT_FONT: Font = Font {
    size: 10,
    bold: false,
};

/// Everything `save` saves and `restore` brings back.
#[derive(Clone, Debug)]
struct DrawingState {
    transform: Transform,
    /// Where drawing is allowed, in pixels; shared between saved states until it changes.
    clip: Option<Arc<Mask>>,
    fill: Paint,
    stroke: Paint,
    line_width: f32,
    line_join: tiny_skia::LineJoin,
    global_alpha: f32,
    blend_mode: BlendMode,
    font: Font,
    text_align: TextAlign,
}

impl Default for DrawingState {
    fn default() -> Self {
        let black = Paint::from(Rgb { r: 0, g: 0, b: 0 });
        Self {
            transform: Transform::identity(),
            clip: None,
            fill: black.clone(),
            stroke: black,
            line_width: 1.0,
            line_join: tiny_skia::LineJoin::Miter,
            global_alpha: 1.0,
            blend_mode: BlendMode::SourceOver,
            font: DEFAULT_FONT,
            text_align: TextAlign::Left,
        }
    }
}

/// An image converted for tiny-skia, kept until the image changes (the paint layer).
struct ConvertedImage {
    image: SourceImage,
    id: u64,
    revision: u64,
}

/// Draws into a [`Pixmap`] in memory, with tiny-skia: anti-aliased, on the CPU.
pub struct SkiaCanvas {
    pixmap: Pixmap,
    state: DrawingState,
    saved: Vec<DrawingState>,
    path: CanvasPath,
    fonts: Fonts,
    converted: Option<ConvertedImage>,
}

impl SkiaCanvas {
    /// A transparent canvas of `width` × `height` pixels; `None` if either is zero.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        Some(Self {
            pixmap: Pixmap::new(width, height)?,
            state: DrawingState::default(),
            saved: Vec::new(),
            path: CanvasPath::default(),
            fonts: Fonts::default(),
            converted: None,
        })
    }

    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    /// Changes the size, which clears the canvas and resets its state, like resizing a browser canvas.
    /// Returns `false` (and changes nothing) if either side is zero.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let Some(pixmap) = Pixmap::new(width, height) else {
            return false;
        };
        self.pixmap = pixmap;
        self.state = DrawingState::default();
        self.saved.clear();
        self.path.clear();
        true
    }

    /// What has been drawn, as premultiplied RGBA.
    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn into_pixmap(self) -> Pixmap {
        self.pixmap
    }

    fn tiny_skia_paint(&self, paint: &Paint) -> Option<tiny_skia::Paint<'static>> {
        Some(tiny_skia::Paint {
            shader: shader(paint, self.state.global_alpha)?,
            blend_mode: self.state.blend_mode,
            anti_alias: true,
            ..tiny_skia::Paint::default()
        })
    }

    /// Fills a path given in the current coordinates (non-zero winding).
    fn fill_user_path(&mut self, path: &Path) {
        let Some(paint) = self.tiny_skia_paint(&self.state.fill) else {
            return;
        };
        let clip = self.state.clip.as_deref();
        self.pixmap
            .fill_path(path, &paint, FillRule::Winding, self.state.transform, clip);
    }

    /// Fills a rectangle the quick way, if it is in one colour, upright, and blended
    /// in a way `rect` knows; returns whether it did.
    fn fill_plain_rect(&mut self, x: f64, y: f64, width: f64, height: f64) -> bool {
        let Paint::Colour(colour) = self.state.fill else {
            return false;
        };
        let transform = self.state.transform;
        let Some(blend) = Blend::of(self.state.blend_mode) else {
            return false;
        };
        if !is_upright(&transform) {
            return false;
        }
        let mut corners = [
            Point::from_xy(x as f32, y as f32),
            Point::from_xy((x + width) as f32, (y + height) as f32),
        ];
        transform.map_points(&mut corners);
        let [a, b] = corners;
        let Some(rect) = Rect::from_ltrb(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y))
        else {
            return true; // nothing to fill
        };
        let colour = colour_of(colour, self.state.global_alpha)
            .premultiply()
            .to_color_u8();
        let rgba = [colour.red(), colour.green(), colour.blue(), colour.alpha()];
        rect::fill_rect(
            &mut self.pixmap,
            rect,
            rgba,
            blend,
            self.state.clip.as_deref(),
        );
        true
    }

    /// Strokes a path given in the current coordinates, so the line width scales with them.
    fn stroke_user_path(&mut self, path: &Path) {
        let Some(paint) = self.tiny_skia_paint(&self.state.stroke) else {
            return;
        };
        let stroke = Stroke {
            width: self.state.line_width,
            line_join: self.state.line_join,
            miter_limit: MITER_LIMIT,
            ..Stroke::default()
        };
        let clip = self.state.clip.as_deref();
        self.pixmap
            .stroke_path(path, &paint, &stroke, self.state.transform, clip);
    }

    /// A path in pixels (the current path, say), taken back into the current coordinates.
    fn to_user_space(&self, path: Path) -> Option<Path> {
        path.transform(self.state.transform.invert()?)
    }

    fn text_path(&mut self, text: &str, x: f64, y: f64) -> Option<Path> {
        let DrawingState {
            font, text_align, ..
        } = self.state;
        self.fonts.text_path(text, font, text_align, x, y)
    }

    /// Converts the image into a pixmap, unless it is the one converted last and unchanged.
    fn convert(&mut self, image: &RgbaImage) {
        let current = self
            .converted
            .as_ref()
            .is_some_and(|c| c.id == image.id() && c.revision == image.revision());
        if !current {
            self.converted = SourceImage::new(image).map(|converted| ConvertedImage {
                image: converted,
                id: image.id(),
                revision: image.revision(),
            });
        }
    }

    fn apply_to_transform(&mut self, change: Transform) {
        self.state.transform = self.state.transform.pre_concat(change);
    }
}

/// Whether a transform keeps rectangles upright: it neither rotates nor skews.
fn is_upright(transform: &Transform) -> bool {
    transform.kx == 0.0 && transform.ky == 0.0
}

impl Canvas for SkiaCanvas {
    fn begin_path(&mut self) {
        self.path.clear();
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.path.move_to(&self.state.transform, x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.path.line_to(&self.state.transform, x, y);
    }

    fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        self.path
            .quadratic_curve_to(&self.state.transform, cx, cy, x, y);
    }

    fn arc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64, anticlockwise: bool) {
        self.ellipse(x, y, radius, radius, 0.0, start, end, anticlockwise);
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
        if radius_x < 0.0 || radius_y < 0.0 {
            return; // the browser throws an IndexSizeError
        }
        let arc = EllipseArc {
            x,
            y,
            radius_x,
            radius_y,
            rotation,
            start,
            end,
            anticlockwise,
        };
        self.path.ellipse(&self.state.transform, &arc);
    }

    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.path.rect(&self.state.transform, x, y, width, height);
    }

    fn close_path(&mut self) {
        self.path.close();
    }

    fn set_fill(&mut self, paint: &Paint) {
        self.state.fill = paint.clone();
    }

    fn set_stroke(&mut self, paint: &Paint) {
        self.state.stroke = paint.clone();
    }

    fn set_line_width(&mut self, width: f64) {
        // Like the browser, ignores widths that are not positive and finite.
        if width > 0.0 && width.is_finite() {
            self.state.line_width = width as f32;
        }
    }

    fn set_line_join(&mut self, join: LineJoin) {
        self.state.line_join = match join {
            LineJoin::Miter => tiny_skia::LineJoin::Miter,
            LineJoin::Round => tiny_skia::LineJoin::Round,
            LineJoin::Bevel => tiny_skia::LineJoin::Bevel,
        };
    }

    fn fill(&mut self) {
        if let Some(path) = self.path.to_path().and_then(|p| self.to_user_space(p)) {
            self.fill_user_path(&path);
        }
    }

    fn stroke(&mut self) {
        if let Some(path) = self.path.to_path().and_then(|p| self.to_user_space(p)) {
            self.stroke_user_path(&path);
        }
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        if self.fill_plain_rect(x, y, width, height) {
            return;
        }
        if let Some(path) = rect_path(&Transform::identity(), x, y, width, height) {
            self.fill_user_path(&path);
        }
    }

    fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        if let Some(path) = rect_path(&Transform::identity(), x, y, width, height) {
            self.stroke_user_path(&path);
        }
    }

    fn clip(&mut self) {
        let path = self.path.to_path();
        let mask = match (&self.state.clip, path) {
            (Some(clip), Some(path)) => {
                let mut mask = Mask::clone(clip);
                mask.intersect_path(&path, FillRule::Winding, true, Transform::identity());
                mask
            }
            (None, Some(path)) => {
                let Some(mut mask) = Mask::new(self.width(), self.height()) else {
                    return;
                };
                mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
                mask
            }
            // An empty path lets nothing through.
            (_, None) => match Mask::new(self.width(), self.height()) {
                Some(mask) => mask,
                None => return,
            },
        };
        self.state.clip = Some(Arc::new(mask));
    }

    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.state.transform =
            Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32);
    }

    fn translate(&mut self, x: f64, y: f64) {
        self.apply_to_transform(Transform::from_translate(x as f32, y as f32));
    }

    fn rotate(&mut self, angle: f64) {
        let (sin, cos) = (angle as f32).sin_cos();
        self.apply_to_transform(Transform::from_row(cos, sin, -sin, cos, 0.0, 0.0));
    }

    fn scale(&mut self, x: f64, y: f64) {
        self.apply_to_transform(Transform::from_scale(x as f32, y as f32));
    }

    fn save(&mut self) {
        self.saved.push(self.state.clone());
    }

    fn restore(&mut self) {
        if let Some(state) = self.saved.pop() {
            self.state = state;
        }
    }

    fn set_global_alpha(&mut self, alpha: f64) {
        // Like the browser, ignores values outside 0 to 1.
        if (0.0..=1.0).contains(&alpha) {
            self.state.global_alpha = alpha as f32;
        }
    }

    fn set_composite(&mut self, composite: Composite) {
        self.state.blend_mode = match composite {
            Composite::SourceOver => BlendMode::SourceOver,
            Composite::Lighter => BlendMode::Plus,
        };
    }

    fn set_font(&mut self, font: Font) {
        self.state.font = font;
    }

    fn set_text_align(&mut self, align: TextAlign) {
        self.state.text_align = align;
    }

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        if let Some(path) = self.text_path(text, x, y) {
            self.fill_user_path(&path);
        }
    }

    fn stroke_text(&mut self, text: &str, x: f64, y: f64) {
        if let Some(path) = self.text_path(text, x, y) {
            self.stroke_user_path(&path);
        }
    }

    fn draw_image(&mut self, image: &RgbaImage, x: f64, y: f64) {
        let transform = self.state.transform.pre_translate(x as f32, y as f32);
        self.convert(image);
        let Some(converted) = &self.converted else {
            return;
        };
        let source = &converted.image;
        let opacity = self.state.global_alpha;
        let clip = self.state.clip.as_deref();
        let placement = Placement::of(&transform);
        match (placement, Blend::of(self.state.blend_mode)) {
            (Some(placement), Some(blend)) => {
                draw_scaled(&mut self.pixmap, source, placement, opacity, blend, clip);
            }
            _ => {
                let paint = PixmapPaint {
                    opacity,
                    blend_mode: self.state.blend_mode,
                    quality: FilterQuality::Bilinear,
                };
                self.pixmap
                    .draw_pixmap(0, 0, source.pixmap.as_ref(), &paint, transform, clip);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, TAU};
    use game_render::{Gradient, Rgba};

    const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
    const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

    fn canvas() -> SkiaCanvas {
        SkiaCanvas::new(20, 20).unwrap()
    }

    /// A pixel as premultiplied RGBA.
    fn pixel(canvas: &SkiaCanvas, x: u32, y: u32) -> [u8; 4] {
        let colour = canvas.pixmap().pixel(x, y).unwrap();
        [colour.red(), colour.green(), colour.blue(), colour.alpha()]
    }

    #[test]
    fn fills_rectangles_and_paths() {
        let mut canvas = canvas();
        canvas.set_fill(&RED.into());
        canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
        canvas.set_fill(&BLUE.into());
        canvas.begin_path();
        canvas.arc(15.0, 15.0, 4.0, 0.0, TAU, false);
        canvas.fill();
        assert_eq!(pixel(&canvas, 5, 5), [255, 0, 0, 255]);
        assert_eq!(pixel(&canvas, 15, 15), [0, 0, 255, 255]);
        assert_eq!(pixel(&canvas, 15, 5), [0; 4]);
    }

    #[test]
    fn transforms_apply_to_everything_drawn() {
        let mut canvas = canvas();
        canvas.translate(10.0, 0.0);
        canvas.scale(2.0, 2.0);
        canvas.set_fill(&RED.into());
        canvas.fill_rect(0.0, 0.0, 2.0, 2.0);
        assert_eq!(pixel(&canvas, 13, 3), [255, 0, 0, 255]);
        assert_eq!(pixel(&canvas, 3, 3), [0; 4]);
        canvas.rotate(FRAC_PI_2);
        canvas.fill_rect(0.0, 0.0, 2.0, 2.0); // now left of the origin
        assert_eq!(pixel(&canvas, 7, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn clips_until_restored() {
        let mut canvas = canvas();
        canvas.save();
        canvas.begin_path();
        canvas.rect(0.0, 0.0, 10.0, 20.0);
        canvas.clip();
        canvas.set_fill(&RED.into());
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        assert_eq!(pixel(&canvas, 15, 5), [0; 4]);
        canvas.restore();
        assert_eq!(canvas.state.fill, Paint::from(Rgb { r: 0, g: 0, b: 0 }));
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        assert_eq!(pixel(&canvas, 15, 5), [0, 0, 0, 255]);
    }

    #[test]
    fn global_alpha_and_lighter_compositing() {
        let mut canvas = canvas();
        canvas.set_fill(&Rgb { r: 100, g: 0, b: 0 }.into());
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        canvas.set_composite(Composite::Lighter);
        canvas.set_global_alpha(0.5);
        canvas.set_fill(&Rgb { r: 200, g: 0, b: 0 }.into());
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        assert_eq!(pixel(&canvas, 5, 5), [200, 0, 0, 255]);
    }

    #[test]
    fn strokes_scale_with_the_transform() {
        let mut canvas = canvas();
        canvas.scale(4.0, 4.0);
        canvas.set_line_width(1.0);
        canvas.set_stroke(&RED.into());
        canvas.begin_path();
        canvas.move_to(0.0, 2.5);
        canvas.line_to(5.0, 2.5);
        canvas.stroke();
        assert_eq!(pixel(&canvas, 10, 8), [255, 0, 0, 255], "4 pixels wide");
        assert_eq!(pixel(&canvas, 10, 13), [0; 4]);
    }

    #[test]
    fn gradients_fill_in_the_current_coordinates() {
        let mut canvas = canvas();
        let gradient = Gradient::linear(0.0, 0.0, 20.0, 0.0)
            .stop(0.0, Rgba::opaque(RED))
            .stop(1.0, Rgba::opaque(BLUE));
        canvas.set_fill(&gradient.into());
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        let left = pixel(&canvas, 0, 0);
        let right = pixel(&canvas, 19, 0);
        assert!(left[0] > 230 && right[2] > 230, "{left:?} {right:?}");
    }

    #[test]
    fn draws_text() {
        let mut canvas = SkiaCanvas::new(60, 20).unwrap();
        canvas.set_font(Font {
            size: 16,
            bold: true,
        });
        canvas.set_fill(&RED.into());
        canvas.fill_text("HUD", 2.0, 16.0);
        let pixels = canvas.pixmap().pixels();
        let painted = pixels.iter().filter(|pixel| pixel.alpha() > 0).count();
        assert!(painted > 50, "{painted}");
    }

    #[test]
    fn draws_images_rotated_too() {
        let image = RgbaImage::from_pixels(2, 2, [255, 0, 0, 255].repeat(4));
        let mut canvas = canvas();
        canvas.draw_image(&image, 1.0, 1.0);
        assert_eq!(pixel(&canvas, 2, 2), [255, 0, 0, 255]);
        canvas.translate(10.0, 10.0);
        canvas.rotate(FRAC_PI_2);
        canvas.draw_image(&image, 0.0, 0.0);
        assert_eq!(pixel(&canvas, 9, 10), [255, 0, 0, 255]);
    }

    #[test]
    fn resizing_clears_the_canvas() {
        let mut canvas = canvas();
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        assert!(canvas.resize(30, 10));
        assert_eq!((canvas.width(), canvas.height()), (30, 10));
        assert_eq!(pixel(&canvas, 5, 5), [0; 4]);
        assert!(!canvas.resize(0, 10));
    }
}
