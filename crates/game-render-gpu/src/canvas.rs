//! The game's [`Canvas`] as a vello [`Scene`]: every call is encoded on the CPU,
//! and the whole frame is drawn on the GPU at once (see [`GpuRenderer`](crate::GpuRenderer)).

use std::collections::HashMap;
use std::sync::Arc;

use game_core::Rgb;
use game_render::{Canvas, Composite, Font, LineJoin, Paint, RgbaImage, TextAlign};
use vello::Scene;
use vello::kurbo::{Affine, BezPath, Cap, Join, Rect, Shape, Stroke};
use vello::peniko::{
    BlendMode, Blob, Compose, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, Mix,
};

use crate::paint::brush;
use crate::path::{CanvasPath, EllipseArc};
use crate::text::Fonts;

/// The browser's miter limit for sharp corners.
const MITER_LIMIT: f64 = 10.0;

/// The canvas' initial font, as in the browser ("10px sans-serif").
const DEFAULT_FONT: Font = Font {
    size: 10,
    bold: false,
};

/// Everything `save` saves and `restore` brings back.
#[derive(Clone, Debug)]
struct DrawingState {
    transform: Affine,
    /// How many clip layers are open in this state: `restore` closes the newer ones.
    clip_layers: usize,
    fill: Paint,
    stroke: Paint,
    line_width: f64,
    line_join: Join,
    global_alpha: f32,
    composite: Composite,
    font: Font,
    text_align: TextAlign,
}

impl Default for DrawingState {
    fn default() -> Self {
        let black = Paint::from(Rgb { r: 0, g: 0, b: 0 });
        Self {
            transform: Affine::IDENTITY,
            clip_layers: 0,
            fill: black.clone(),
            stroke: black,
            line_width: 1.0,
            line_join: Join::Miter,
            global_alpha: 1.0,
            composite: Composite::SourceOver,
            font: DEFAULT_FONT,
            text_align: TextAlign::Left,
        }
    }
}

/// An image uploaded to vello, kept until the image changes (the paint layer).
struct ConvertedImage {
    data: ImageData,
    revision: u64,
}

/// Records what the game draws into a vello [`Scene`], to be drawn on the GPU.
///
/// Unlike the browser's canvas, it does not keep its pixels between frames:
/// [`begin_frame`](Self::begin_frame) starts with an empty, transparent picture
/// (the game paints its background at the start of every frame anyway).
pub struct GpuCanvas {
    scene: Scene,
    width: u32,
    height: u32,
    state: DrawingState,
    saved: Vec<DrawingState>,
    path: CanvasPath,
    fonts: Fonts,
    /// Clip layers pushed onto the scene and not yet popped.
    open_layers: usize,
    images: HashMap<u64, ConvertedImage>,
}

impl GpuCanvas {
    /// An empty canvas of `width` × `height` pixels.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            scene: Scene::new(),
            width,
            height,
            state: DrawingState::default(),
            saved: Vec::new(),
            path: CanvasPath::default(),
            fonts: Fonts::default(),
            open_layers: 0,
            images: HashMap::new(),
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Starts a new frame of `width` × `height` pixels: forgets what was drawn and
    /// resets the state, like a freshly sized browser canvas.
    pub fn begin_frame(&mut self, width: u32, height: u32) {
        self.scene.reset();
        self.width = width;
        self.height = height;
        self.state = DrawingState::default();
        self.saved.clear();
        self.path.clear();
        self.open_layers = 0;
    }

    /// The frame drawn since [`begin_frame`](Self::begin_frame), with every
    /// clip that is still open closed.
    pub fn finish(&mut self) -> &Scene {
        self.close_layers_down_to(0);
        self.saved.clear();
        self.state.clip_layers = 0;
        &self.scene
    }

    fn close_layers_down_to(&mut self, layers: usize) {
        while self.open_layers > layers {
            self.scene.pop_layer();
            self.open_layers -= 1;
        }
    }

    /// The whole canvas, in pixels.
    fn bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, f64::from(self.width), f64::from(self.height))
    }

    /// Draws with the current composite mode: "lighter" adds the drawing to what
    /// is there, through a layer that is blended with `Plus`.
    ///
    /// Vello's clip layers are isolated for now (linebender/vello#1198), so inside
    /// a clip, "lighter" adds to the clip's content only, not to what is below
    /// it; the game draws its lights outside of clips.
    fn draw(&mut self, encode: impl FnOnce(&mut Scene)) {
        let lighter = self.state.composite == Composite::Lighter;
        if lighter {
            let plus = BlendMode::new(Mix::Normal, Compose::Plus);
            let bounds = self.bounds();
            self.scene
                .push_layer(Fill::NonZero, plus, 1.0, Affine::IDENTITY, &bounds);
        }
        encode(&mut self.scene);
        if lighter {
            self.scene.pop_layer();
        }
    }

    /// Fills a shape given in the current coordinates (non-zero winding).
    fn fill_user_shape(&mut self, shape: &impl Shape) {
        let Some(brush) = brush(&self.state.fill, self.state.global_alpha) else {
            return;
        };
        let transform = self.state.transform;
        self.draw(|scene| scene.fill(Fill::NonZero, transform, &brush, None, shape));
    }

    /// Strokes a shape given in the current coordinates, so the line width scales with them.
    fn stroke_user_shape(&mut self, shape: &impl Shape) {
        let Some(brush) = brush(&self.state.stroke, self.state.global_alpha) else {
            return;
        };
        let style = Stroke::new(self.state.line_width)
            .with_join(self.state.line_join)
            .with_miter_limit(MITER_LIMIT)
            .with_caps(Cap::Butt);
        let transform = self.state.transform;
        self.draw(|scene| scene.stroke(&style, transform, &brush, None, shape));
    }

    /// The current path (in pixels), taken back into the current coordinates.
    fn path_in_user_space(&self) -> Option<BezPath> {
        if self.path.is_empty() || self.state.transform.determinant() == 0.0 {
            return None;
        }
        let mut path = self.path.path().clone();
        path.apply_affine(self.state.transform.inverse());
        Some(path)
    }

    fn text_path(&mut self, text: &str, x: f64, y: f64) -> Option<BezPath> {
        let DrawingState {
            font, text_align, ..
        } = self.state;
        self.fonts.text_path(text, font, text_align, x, y)
    }

    /// The image in vello's terms, converted again only when it changed.
    fn converted(&mut self, image: &RgbaImage) -> ImageData {
        let current = self
            .images
            .get(&image.id())
            .filter(|converted| converted.revision == image.revision());
        if let Some(converted) = current {
            return converted.data.clone();
        }
        // A new blob, with an identity of its own, makes vello upload it again.
        let data = ImageData {
            data: Blob::new(Arc::new(image.pixels().to_vec())),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width: image.width(),
            height: image.height(),
        };
        let converted = ConvertedImage {
            data: data.clone(),
            revision: image.revision(),
        };
        self.images.insert(image.id(), converted);
        data
    }

    fn apply_to_transform(&mut self, change: Affine) {
        self.state.transform *= change;
    }
}

impl Canvas for GpuCanvas {
    fn begin_path(&mut self) {
        self.path.clear();
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.path.move_to(self.state.transform, x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.path.line_to(self.state.transform, x, y);
    }

    fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        self.path
            .quadratic_curve_to(self.state.transform, cx, cy, x, y);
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
        self.path.ellipse(self.state.transform, &arc);
    }

    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.path.rect(self.state.transform, x, y, width, height);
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
            self.state.line_width = width;
        }
    }

    fn set_line_join(&mut self, join: LineJoin) {
        self.state.line_join = match join {
            LineJoin::Miter => Join::Miter,
            LineJoin::Round => Join::Round,
            LineJoin::Bevel => Join::Bevel,
        };
    }

    fn fill(&mut self) {
        if self.path.is_empty() {
            return;
        }
        let Some(brush) = brush(&self.state.fill, self.state.global_alpha) else {
            return;
        };
        // The path is in pixels already; the gradient is in the current coordinates.
        let brush_transform = Some(self.state.transform);
        let path = self.path.path().clone();
        self.draw(|scene| {
            scene.fill(
                Fill::NonZero,
                Affine::IDENTITY,
                &brush,
                brush_transform,
                &path,
            );
        });
    }

    fn stroke(&mut self) {
        if let Some(path) = self.path_in_user_space() {
            self.stroke_user_shape(&path);
        }
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.fill_user_shape(&Rect::new(x, y, x + width, y + height).abs());
    }

    fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let mut path = CanvasPath::default();
        path.rect(Affine::IDENTITY, x, y, width, height);
        self.stroke_user_shape(path.path());
    }

    fn clip(&mut self) {
        // An empty path lets nothing through, as an empty clip layer does.
        let path = self.path.path().clone();
        self.scene
            .push_clip_layer(Fill::NonZero, Affine::IDENTITY, &path);
        self.open_layers += 1;
        self.state.clip_layers = self.open_layers;
    }

    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.state.transform = Affine::new([a, b, c, d, e, f]);
    }

    fn translate(&mut self, x: f64, y: f64) {
        self.apply_to_transform(Affine::translate((x, y)));
    }

    fn rotate(&mut self, angle: f64) {
        self.apply_to_transform(Affine::rotate(angle));
    }

    fn scale(&mut self, x: f64, y: f64) {
        self.apply_to_transform(Affine::scale_non_uniform(x, y));
    }

    fn save(&mut self) {
        self.saved.push(self.state.clone());
    }

    fn restore(&mut self) {
        if let Some(state) = self.saved.pop() {
            self.close_layers_down_to(state.clip_layers);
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
        self.state.composite = composite;
    }

    fn set_font(&mut self, font: Font) {
        self.state.font = font;
    }

    fn set_text_align(&mut self, align: TextAlign) {
        self.state.text_align = align;
    }

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        if let Some(path) = self.text_path(text, x, y) {
            self.fill_user_shape(&path);
        }
    }

    fn stroke_text(&mut self, text: &str, x: f64, y: f64) {
        if let Some(path) = self.text_path(text, x, y) {
            self.stroke_user_shape(&path);
        }
    }

    fn draw_image(&mut self, image: &RgbaImage, x: f64, y: f64) {
        if image.width() == 0 || image.height() == 0 {
            return;
        }
        let data = self.converted(image);
        let image = ImageBrush::new(data).with_alpha(self.state.global_alpha);
        let transform = self.state.transform * Affine::translate((x, y));
        self.draw(|scene| scene.draw_image(&image, transform));
    }
}

/// So that a frame's content can be checked without a GPU.
#[cfg(test)]
impl GpuCanvas {
    fn encoding(&self) -> &vello::low_level::vello_encoding::Encoding {
        self.scene.encoding()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, TAU};
    use game_render::{Gradient, Rgba};

    const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
    const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

    fn canvas() -> GpuCanvas {
        GpuCanvas::new(20, 20)
    }

    /// How many drawing objects (fills, strokes, layers) the frame holds.
    fn draw_objects(canvas: &GpuCanvas) -> usize {
        canvas.encoding().draw_tags.len()
    }

    #[test]
    fn fills_and_strokes_become_draw_objects() {
        let mut canvas = canvas();
        canvas.set_fill(&RED.into());
        canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
        canvas.begin_path();
        canvas.arc(15.0, 15.0, 4.0, 0.0, TAU, false);
        canvas.fill();
        canvas.stroke();
        canvas.stroke_rect(1.0, 1.0, 5.0, 5.0);
        assert_eq!(draw_objects(&canvas), 4);
    }

    #[test]
    fn nothing_to_draw_draws_nothing() {
        let mut canvas = canvas();
        canvas.begin_path();
        canvas.fill();
        canvas.stroke();
        canvas.set_fill(&Gradient::linear(0.0, 0.0, 1.0, 0.0).into());
        canvas.fill_rect(0.0, 0.0, 5.0, 5.0);
        canvas.set_stroke(&Gradient::linear(0.0, 0.0, 1.0, 0.0).into());
        canvas.stroke_rect(0.0, 0.0, 5.0, 5.0);
        canvas.move_to(0.0, 0.0);
        canvas.line_to(5.0, 5.0);
        canvas.scale(0.0, 1.0);
        canvas.stroke(); // the transform cannot be inverted
        canvas.draw_image(&RgbaImage::new(0, 0), 0.0, 0.0);
        canvas.fill_text(" ", 0.0, 0.0);
        canvas.stroke_text(" ", 0.0, 0.0);
        assert_eq!(draw_objects(&canvas), 0);
    }

    #[test]
    fn clips_are_closed_by_restore_and_at_the_end() {
        let mut canvas = canvas();
        canvas.save();
        canvas.begin_path();
        canvas.rect(0.0, 0.0, 10.0, 20.0);
        canvas.clip();
        canvas.save();
        canvas.clip();
        assert_eq!(canvas.open_layers, 2);
        canvas.restore();
        assert_eq!(canvas.open_layers, 1, "the outer clip stays");
        canvas.restore();
        assert_eq!(canvas.open_layers, 0);
        canvas.restore(); // one restore too many changes nothing
        canvas.clip();
        canvas.finish();
        assert_eq!(canvas.open_layers, 0);
        assert_eq!(canvas.encoding().n_open_clips, 0);
    }

    #[test]
    fn lighter_draws_through_a_layer_of_its_own() {
        let mut canvas = canvas();
        canvas.set_fill(&RED.into());
        canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
        let plain = draw_objects(&canvas);
        canvas.set_composite(Composite::Lighter);
        canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
        // A layer is two draw objects: its start and its end.
        assert_eq!(draw_objects(&canvas), plain + 3);
        canvas.set_composite(Composite::SourceOver);
        canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
        assert_eq!(draw_objects(&canvas), plain + 4);
    }

    #[test]
    fn state_comes_back_with_restore() {
        let mut canvas = canvas();
        canvas.save();
        canvas.translate(10.0, 0.0);
        canvas.scale(2.0, 2.0);
        canvas.rotate(FRAC_PI_2);
        canvas.set_fill(&BLUE.into());
        canvas.set_stroke(&Rgba::new(RED, 0.5).into());
        canvas.set_line_width(3.0);
        canvas.set_line_width(-1.0);
        canvas.set_line_width(f64::NAN);
        canvas.set_line_join(LineJoin::Bevel);
        canvas.set_global_alpha(0.5);
        canvas.set_global_alpha(2.0);
        canvas.set_font(Font {
            size: 20,
            bold: true,
        });
        canvas.set_text_align(TextAlign::Centre);
        assert_eq!(canvas.state.line_width, 3.0);
        assert_eq!(canvas.state.global_alpha, 0.5);
        let corner = canvas.state.transform * vello::kurbo::Point::new(1.0, 0.0);
        assert!((corner.x - 10.0).abs() < 1e-9 && (corner.y - 2.0).abs() < 1e-9);
        canvas.restore();
        assert_eq!(canvas.state.transform, Affine::IDENTITY);
        assert_eq!(canvas.state.fill, Paint::from(Rgb { r: 0, g: 0, b: 0 }));
        assert_eq!(canvas.state.line_join, Join::Miter);
        assert_eq!(canvas.state.font, DEFAULT_FONT);
    }

    #[test]
    fn paths_are_built_in_pixels() {
        let mut canvas = canvas();
        canvas.set_transform(2.0, 0.0, 0.0, 2.0, 1.0, 1.0);
        canvas.begin_path();
        canvas.move_to(0.0, 0.0);
        canvas.line_to(2.0, 0.0);
        canvas.quadratic_curve_to(3.0, 1.0, 2.0, 2.0);
        canvas.ellipse(1.0, 1.0, 1.0, 0.5, 0.0, 0.0, TAU, false);
        canvas.ellipse(1.0, 1.0, -1.0, 0.5, 0.0, 0.0, TAU, false);
        canvas.close_path();
        let bounds = canvas.path.path().bounding_box();
        assert_eq!((bounds.x0, bounds.y0), (1.0, 1.0));
        let user = canvas.path_in_user_space().unwrap().bounding_box();
        assert!(user.x0.abs() < 1e-9 && user.y0.abs() < 1e-9, "{user:?}");
    }

    #[test]
    fn images_are_converted_once_per_revision() {
        let mut image = RgbaImage::from_pixels(2, 2, [255, 0, 0, 255].repeat(4));
        let mut canvas = canvas();
        canvas.draw_image(&image, 1.0, 1.0);
        let first = canvas.converted(&image).data.id();
        assert_eq!(canvas.converted(&image).data.id(), first);
        image.pixels_mut()[0] = 0;
        assert_ne!(canvas.converted(&image).data.id(), first);
        canvas.set_composite(Composite::Lighter);
        canvas.draw_image(&image, 1.0, 1.0);
        assert_eq!(draw_objects(&canvas), 4);
    }

    #[test]
    fn text_fills_and_strokes() {
        let mut canvas = GpuCanvas::new(60, 20);
        canvas.set_fill(&RED.into());
        canvas.fill_text("HUD", 2.0, 16.0);
        canvas.stroke_text("HUD", 2.0, 16.0);
        assert_eq!(draw_objects(&canvas), 2);
    }

    #[test]
    fn a_new_frame_starts_empty() {
        let mut canvas = canvas();
        canvas.save();
        canvas.translate(3.0, 0.0);
        canvas.clip();
        canvas.fill_rect(0.0, 0.0, 20.0, 20.0);
        canvas.begin_frame(30, 10);
        assert_eq!((canvas.width(), canvas.height()), (30, 10));
        assert_eq!(draw_objects(&canvas), 0);
        assert_eq!(canvas.open_layers, 0);
        assert_eq!(canvas.state.transform, Affine::IDENTITY);
        assert!(canvas.saved.is_empty());
    }
}
