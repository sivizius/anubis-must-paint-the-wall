//! Text, from the embedded Noto Sans (SIL Open Font License 1.1, see
//! `fonts/OFL.txt`): glyph outlines become paths, laid out on the baseline
//! without kerning or shaping, which the game's short Latin texts don't need.

use std::collections::HashMap;

use game_render::{Font, TextAlign};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use tiny_skia::{Path, PathBuilder, Transform};

/// Noto Sans, reduced to Latin letters and common punctuation (see CREDITS.md).
const REGULAR_FONT: &[u8] = include_bytes!("../fonts/NotoSans-Regular.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../fonts/NotoSans-Bold.ttf");

/// The glyph drawn for characters the font lacks (an empty box).
const MISSING_GLYPH: GlyphId = GlyphId::NOTDEF;

/// One glyph, in font units with y pointing up.
#[derive(Clone, Debug)]
struct Glyph {
    /// `None` for glyphs without ink, such as the space.
    outline: Option<Path>,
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
    let mut outline = OutlinePath(PathBuilder::new());
    let drawn = font
        .outline_glyphs()
        .get(id)
        .is_some_and(|glyph| glyph.draw(unscaled, &mut outline).is_ok());
    let advance = font
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .advance_width(id);
    Glyph {
        outline: drawn.then(|| outline.0.finish()).flatten(),
        advance: advance.unwrap_or(0.0),
    }
}

/// Collects a glyph's outline into a tiny-skia path.
struct OutlinePath(PathBuilder);

impl OutlinePen for OutlinePath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.0.close();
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
    ) -> Option<Path> {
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
        let baseline = y as f32;
        let mut builder = PathBuilder::new();
        for character in text.chars() {
            let glyph = typeface.glyph(character);
            // Font units have y pointing up, the canvas has it pointing down.
            let placement = Transform::from_row(scale, 0.0, 0.0, -scale, pen_x, baseline);
            if let Some(outline) = glyph.outline.clone().and_then(|o| o.transform(placement)) {
                builder.push_path(&outline);
            }
            pen_x += glyph.advance * scale;
        }
        builder.finish()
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

    const HUD: Font = Font {
        size: 20,
        bold: false,
    };

    fn bounds(text: &str, font: Font, align: TextAlign) -> tiny_skia::Rect {
        Fonts::default()
            .text_path(text, font, align, 100.0, 50.0)
            .expect("ink")
            .bounds()
    }

    #[test]
    fn text_sits_on_the_baseline() {
        let bounds = bounds("Wall", HUD, TextAlign::Left);
        assert!(
            bounds.left() >= 100.0 && bounds.left() < 102.0,
            "{bounds:?}"
        );
        assert!((bounds.bottom() - 50.0).abs() < 0.5, "{bounds:?}");
        assert!(bounds.top() > 50.0 - 20.0, "{bounds:?}");
    }

    #[test]
    fn aligns_around_the_anchor() {
        let left = bounds("Try Again", HUD, TextAlign::Left);
        let centre = bounds("Try Again", HUD, TextAlign::Centre);
        let right = bounds("Try Again", HUD, TextAlign::Right);
        assert!(right.right() <= 100.0 && right.right() > 98.0, "{right:?}");
        assert!(
            (centre.left() + centre.right() - 200.0).abs() < 2.0,
            "{centre:?}"
        );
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

    #[test]
    fn every_character_the_game_draws_is_in_the_font() {
        let charmap = FontRef::new(REGULAR_FONT).unwrap().charmap();
        for character in "Wall Painted: 100% · × … π Credits – “Aida” ’".chars() {
            assert!(charmap.map(character).is_some(), "{character:?}");
        }
    }
}
