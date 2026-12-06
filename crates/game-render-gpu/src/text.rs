//! Text, from the same embedded Noto Sans as `game-render-skia` (SIL Open Font
//! License 1.1, see `crates/game-render-skia/fonts/OFL.txt`): glyph outlines
//! become paths, laid out on the baseline without kerning or shaping, which the
//! game's short Latin texts don't need. Both backends lay text out alike, so
//! their frames can be compared.

use std::collections::HashMap;

use game_render::{Font, TextAlign};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use vello::kurbo::{Affine, BezPath};

/// Noto Sans, reduced to Latin letters and common punctuation (see CREDITS.md);
/// the files of the tiny-skia backend, so that the repository holds them once.
const REGULAR_FONT: &[u8] = include_bytes!("../../game-render-skia/fonts/NotoSans-Regular.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../../game-render-skia/fonts/NotoSans-Bold.ttf");

/// The glyph drawn for characters the font lacks (an empty box).
const MISSING_GLYPH: GlyphId = GlyphId::NOTDEF;

/// One glyph, in font units with y pointing up.
#[derive(Clone, Debug)]
struct Glyph {
    /// `None` for glyphs without ink, such as the space.
    outline: Option<BezPath>,
    advance: f32,
}

/// A typeface with the glyphs it has drawn so far.
struct Typeface {
    font: FontRef<'static>,
    glyphs: HashMap<char, Glyph>,
}

impl Typeface {
    fn parse(data: &'static [u8]) -> Self {
        Self {
            font: FontRef::new(data).expect("the embedded font is valid"),
            glyphs: HashMap::new(),
        }
    }

    fn units_per_em(&self) -> f32 {
        f32::from(
            self.font
                .metrics(Size::unscaled(), LocationRef::default())
                .units_per_em,
        )
    }

    fn glyph(&mut self, character: char) -> &Glyph {
        let font = &self.font;
        self.glyphs
            .entry(character)
            .or_insert_with(|| load_glyph(font, character))
    }
}

/// A glyph's outline and advance, in font units.
fn load_glyph(font: &FontRef<'static>, character: char) -> Glyph {
    let id = font.charmap().map(character).unwrap_or(MISSING_GLYPH);
    let unscaled = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
    let mut outline = OutlinePath(BezPath::new());
    let drawn = font
        .outline_glyphs()
        .get(id)
        .is_some_and(|glyph| glyph.draw(unscaled, &mut outline).is_ok());
    let advance = font
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .advance_width(id);
    let has_ink = drawn && !outline.0.elements().is_empty();
    Glyph {
        outline: has_ink.then_some(outline.0),
        advance: advance.unwrap_or(0.0),
    }
}

/// Collects a glyph's outline into a kurbo path.
struct OutlinePath(BezPath);

impl OutlinePen for OutlinePath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), f64::from(y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), f64::from(y)));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0
            .quad_to((f64::from(x1), f64::from(y1)), (f64::from(x), f64::from(y)));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.curve_to(
            (f64::from(x1), f64::from(y1)),
            (f64::from(x2), f64::from(y2)),
            (f64::from(x), f64::from(y)),
        );
    }

    fn close(&mut self) {
        self.0.close_path();
    }
}

/// The regular and the bold typeface.
pub struct Fonts {
    regular: Typeface,
    bold: Typeface,
}

impl Default for Fonts {
    fn default() -> Self {
        Self {
            regular: Typeface::parse(REGULAR_FONT),
            bold: Typeface::parse(BOLD_FONT),
        }
    }
}

impl Fonts {
    /// The outline of `text` in `font`, as a path in the canvas' coordinates, with
    /// the baseline at `y` and aligned at `x`; `None` if nothing would be drawn.
    pub fn text_path(
        &mut self,
        text: &str,
        font: Font,
        align: TextAlign,
        x: f64,
        y: f64,
    ) -> Option<BezPath> {
        let typeface = if font.bold {
            &mut self.bold
        } else {
            &mut self.regular
        };
        let scale = f32::from(font.size) / typeface.units_per_em();
        let width: f32 = text
            .chars()
            .map(|character| typeface.glyph(character).advance * scale)
            .sum();
        let mut pen_x = x as f32 - alignment_offset(align, width);
        let mut path = BezPath::new();
        let scale = f64::from(scale);
        for character in text.chars() {
            let glyph = typeface.glyph(character);
            if let Some(outline) = &glyph.outline {
                // Font units have y pointing up, the canvas has it pointing down.
                let placement = Affine::new([scale, 0.0, 0.0, -scale, f64::from(pen_x), y]);
                path.extend(outline.iter().map(|element| placement * element));
            }
            pen_x += glyph.advance * scale as f32;
        }
        (!path.elements().is_empty()).then_some(path)
    }
}

/// How far text of `width` starts left of its anchor.
fn alignment_offset(align: TextAlign, width: f32) -> f32 {
    match align {
        TextAlign::Left => 0.0,
        TextAlign::Centre => width / 2.0,
        TextAlign::Right => width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vello::kurbo::{Rect, Shape};

    const HUD: Font = Font {
        size: 20,
        bold: false,
    };

    fn bounds(text: &str, font: Font, align: TextAlign) -> Rect {
        Fonts::default()
            .text_path(text, font, align, 100.0, 50.0)
            .expect("ink")
            .bounding_box()
    }

    #[test]
    fn text_sits_on_the_baseline() {
        let bounds = bounds("Wall", HUD, TextAlign::Left);
        assert!(bounds.x0 >= 100.0 && bounds.x0 < 102.0, "{bounds:?}");
        assert!((bounds.y1 - 50.0).abs() < 0.5, "{bounds:?}");
        assert!(bounds.y0 > 50.0 - 20.0, "{bounds:?}");
    }

    #[test]
    fn aligns_around_the_anchor() {
        let left = bounds("Try Again", HUD, TextAlign::Left);
        let centre = bounds("Try Again", HUD, TextAlign::Centre);
        let right = bounds("Try Again", HUD, TextAlign::Right);
        assert!(right.x1 <= 100.0 && right.x1 > 98.0, "{right:?}");
        assert!((centre.x0 + centre.x1 - 200.0).abs() < 2.0, "{centre:?}");
        assert!((left.width() - right.width()).abs() < 1e-3);
    }

    #[test]
    fn bold_is_wider() {
        let bold = Font { bold: true, ..HUD };
        assert!(
            bounds("Paused", bold, TextAlign::Left).width()
                > bounds("Paused", HUD, TextAlign::Left).width()
        );
    }

    #[test]
    fn spaces_have_no_ink_but_take_room() {
        let mut fonts = Fonts::default();
        assert!(
            fonts
                .text_path(" ", HUD, TextAlign::Left, 0.0, 0.0)
                .is_none()
        );
        let spaced = bounds("a  b", HUD, TextAlign::Left);
        assert!(spaced.width() > bounds("ab", HUD, TextAlign::Left).width());
    }
}
