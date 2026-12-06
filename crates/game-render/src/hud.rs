//! The heads-up display: the pointer circle, the painted share of the wall,
//! the time, the paint left on the brush, and the swatches to choose a paint.

use core::f64::consts::TAU;

use game_core::layout::{PAINT_BAR, Rect, paint_swatch_rect};
use game_core::paint::PaintLook;
use game_core::{Game, MAX_PAINT, PAINTS, format_time};

use crate::canvas::{Canvas, Font, Rgba, TextAlign};
use crate::palette::{BLACK, DANGER, HIGHLIGHT, WHITE};
use crate::shapes::{fill_triangles, wall_paint_style};

const HUD_FONT: Font = Font {
    size: 16,
    bold: true,
};
/// Baseline of the texts at the top.
const TEXT_Y: f64 = 26.0;
const POINTER_CIRCLE: Rgba = Rgba::new(HIGHLIGHT, 0.5);
const POINTER_RADIUS: f64 = 12.0;
/// Below this much paint, the bar turns red.
const LOW_PAINT: f64 = 20.0;
const SWATCH_OUTLINE: Rgba = Rgba::new(WHITE, 0.35);
const PLUS_OUTLINE: Rgba = Rgba::new(BLACK, 0.6);

/// The HUD, with a circle where the pointer is held (`pointer`, while the game goes on).
pub fn draw_hud(canvas: &mut dyn Canvas, game: &Game, pointer: Option<(f64, f64)>) {
    if let Some((x, y)) = pointer.filter(|_| !game.is_over()) {
        canvas.set_stroke(&POINTER_CIRCLE.into());
        canvas.set_line_width(2.0);
        canvas.begin_path();
        canvas.arc(x, y, POINTER_RADIUS, 0.0, TAU, false);
        canvas.stroke();
    }

    canvas.set_fill(&WHITE.into());
    canvas.set_font(HUD_FONT);
    canvas.set_text_align(TextAlign::Left);
    let painted = format!("Wall Painted: {}%", game.painted_percent());
    canvas.fill_text(&painted, 20.0, TEXT_Y);
    let time = format!("Time: {}", format_time(game.elapsed()));
    canvas.fill_text(&time, 192.0, TEXT_Y);
    canvas.fill_text("Brush Paint:", 318.0, TEXT_Y);

    draw_paint_bar(canvas, game);
    draw_paint_swatches(canvas, game);
}

/// The bar showing the paint left on the brush: in the current paint, or red when low.
fn draw_paint_bar(canvas: &mut dyn Canvas, game: &Game) {
    canvas.set_stroke(&WHITE.into());
    canvas.set_line_width(2.0);
    canvas.stroke_rect(PAINT_BAR.x, PAINT_BAR.y, PAINT_BAR.width, PAINT_BAR.height);

    let inner = Rect::new(
        PAINT_BAR.x + 2.0,
        PAINT_BAR.y + 2.0,
        PAINT_BAR.width - 4.0,
        PAINT_BAR.height - 4.0,
    );
    let paint = game.player().paint;
    let fill = if paint > LOW_PAINT {
        wall_paint_style(game.current_paint(), 0.0, inner.y, 0.0, inner.bottom())
    } else {
        DANGER.into()
    };
    canvas.set_fill(&fill);
    canvas.fill_rect(
        inner.x,
        inner.y,
        paint * inner.width / MAX_PAINT,
        inner.height,
    );
}

/// A swatch for every paint; a marker below the selected one, a "+" on the custom colour.
fn draw_paint_swatches(canvas: &mut dyn Canvas, game: &Game) {
    let selection = game.paint_selection();
    for (index, info) in PAINTS.iter().enumerate() {
        let rect = paint_swatch_rect(index);
        let selected = info.id == selection.id;
        let paint = selection.paint(info.id);
        canvas.set_fill(&wall_paint_style(paint, 0.0, rect.y, 0.0, rect.bottom()));
        canvas.fill_rect(rect.x, rect.y, rect.width, rect.height);

        if info.look == PaintLook::Custom {
            draw_plus(canvas, rect);
        }

        if selected {
            canvas.set_stroke(&WHITE.into());
            canvas.set_line_width(2.5);
        } else {
            canvas.set_stroke(&SWATCH_OUTLINE.into());
            canvas.set_line_width(1.0);
        }
        canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height);
        if selected {
            draw_selection_marker(canvas, rect);
        }
    }
}

/// The "+" that marks the swatch opening the colour picker.
fn draw_plus(canvas: &mut dyn Canvas, swatch: Rect) {
    let x = swatch.x + swatch.width / 2.0;
    let y = swatch.y + 15.0;
    canvas.set_font(HUD_FONT);
    canvas.set_text_align(TextAlign::Centre);
    canvas.set_line_width(3.0);
    canvas.set_stroke(&PLUS_OUTLINE.into());
    canvas.stroke_text("+", x, y);
    canvas.set_fill(&WHITE.into());
    canvas.fill_text("+", x, y);
    canvas.set_text_align(TextAlign::Left);
}

/// A small triangle below the selected swatch, pointing up at it.
fn draw_selection_marker(canvas: &mut dyn Canvas, swatch: Rect) {
    let x = swatch.x + swatch.width / 2.0;
    let y = swatch.bottom();
    canvas.set_fill(&WHITE.into());
    fill_triangles(
        canvas,
        &[[(x, y + 3.0), (x - 4.0, y + 8.0), (x + 4.0, y + 8.0)]],
    );
}
