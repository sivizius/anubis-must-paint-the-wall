//! The 2D canvas the game draws on: the subset of the browser's canvas API the
//! game uses, without any browser types, so that a native backend can implement
//! it as well (see `docs/adr/0001-rust-wasm.md`, section 3).

use game_core::Rgb;

use crate::image::RgbaImage;

/// A colour with an opacity from 0 (transparent) to 1 (opaque).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub rgb: Rgb,
    pub alpha: f64,
}

impl Rgba {
    pub const fn new(rgb: Rgb, alpha: f64) -> Self {
        Self { rgb, alpha }
    }

    pub const fn opaque(rgb: Rgb) -> Self {
        Self::new(rgb, 1.0)
    }
}

impl From<Rgb> for Rgba {
    fn from(rgb: Rgb) -> Self {
        Self::opaque(rgb)
    }
}

/// One colour of a gradient, at `offset` from 0 (start) to 1 (end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColourStop {
    pub offset: f64,
    pub colour: Rgba,
}

/// The geometry of a gradient, in the coordinates current when it is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientShape {
    /// Along the line from `(x0, y0)` to `(x1, y1)`.
    Linear { x0: f64, y0: f64, x1: f64, y1: f64 },
    /// From the circle at `(x0, y0)` with radius `r0` to the one at `(x1, y1)` with radius `r1`.
    Radial {
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
    },
}

/// A linear or radial gradient.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub shape: GradientShape,
    pub stops: Vec<ColourStop>,
}

impl Gradient {
    pub fn linear(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Self {
            shape: GradientShape::Linear { x0, y0, x1, y1 },
            stops: Vec::new(),
        }
    }

    /// A radial gradient from the centre `(x, y)` to the circle of `radius` around it.
    pub fn radial(x: f64, y: f64, radius: f64) -> Self {
        Self {
            shape: GradientShape::Radial {
                x0: x,
                y0: y,
                r0: 0.0,
                x1: x,
                y1: y,
                r1: radius,
            },
            stops: Vec::new(),
        }
    }

    /// Adds a colour stop; stops are given in increasing order.
    pub fn stop(mut self, offset: f64, colour: impl Into<Rgba>) -> Self {
        self.stops.push(ColourStop {
            offset,
            colour: colour.into(),
        });
        self
    }
}

/// What fills or strokes are painted with.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Colour(Rgba),
    Gradient(Gradient),
}

impl From<Rgb> for Paint {
    fn from(rgb: Rgb) -> Self {
        Self::Colour(Rgba::opaque(rgb))
    }
}

impl From<Rgba> for Paint {
    fn from(colour: Rgba) -> Self {
        Self::Colour(colour)
    }
}

impl From<Gradient> for Paint {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

/// How the corners of strokes are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

/// How new drawing is combined with what is already there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Composite {
    /// Drawn over (the default).
    SourceOver,
    /// Colours are added, which brightens (the canvas' "lighter").
    Lighter,
}

/// Horizontal alignment of text at its anchor point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Centre,
    Right,
}

/// The game's font, in a size and weight; each backend picks the typeface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Font {
    pub size: u16,
    pub bold: bool,
}

/// A 2D canvas: paths, fills and strokes, clipping, transforms and state, like
/// the browser's `CanvasRenderingContext2D`. Angles are in radians, clockwise.
pub trait Canvas {
    // ---- Paths ----
    fn begin_path(&mut self);
    fn move_to(&mut self, x: f64, y: f64);
    fn line_to(&mut self, x: f64, y: f64);
    fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64);
    fn arc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64, anticlockwise: bool);
    #[allow(clippy::too_many_arguments)]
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
    );
    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64);
    fn close_path(&mut self);

    // ---- Filling and stroking ----
    fn set_fill(&mut self, paint: &Paint);
    fn set_stroke(&mut self, paint: &Paint);
    fn set_line_width(&mut self, width: f64);
    fn set_line_join(&mut self, join: LineJoin);
    /// Fills the current path (non-zero winding).
    fn fill(&mut self);
    fn stroke(&mut self);
    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64);
    fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64);
    /// Restricts further drawing to the current path, until `restore`.
    fn clip(&mut self);

    // ---- Transforms and state ----
    /// Replaces the transform by `[a c e; b d f]`, as `setTransform` does.
    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
    fn translate(&mut self, x: f64, y: f64);
    fn rotate(&mut self, angle: f64);
    fn scale(&mut self, x: f64, y: f64);
    /// Saves the transform, clip, paints, line style, alpha, composite and font.
    fn save(&mut self);
    fn restore(&mut self);
    fn set_global_alpha(&mut self, alpha: f64);
    fn set_composite(&mut self, composite: Composite);

    // ---- Text ----
    fn set_font(&mut self, font: Font);
    fn set_text_align(&mut self, align: TextAlign);
    fn fill_text(&mut self, text: &str, x: f64, y: f64);
    fn stroke_text(&mut self, text: &str, x: f64, y: f64);

    // ---- Images ----
    /// Draws an image unscaled with its top left corner at `(x, y)`, under the current transform.
    fn draw_image(&mut self, image: &RgbaImage, x: f64, y: f64);
}
