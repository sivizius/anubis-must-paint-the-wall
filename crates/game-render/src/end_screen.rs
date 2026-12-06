//! The screen shown once the game is over: why it ended, and a button to play again.

use game_core::EndScreen;
use game_core::layout::{RETRY_BUTTON, VIEW_HEIGHT, VIEW_WIDTH};

use crate::canvas::{Canvas, Font, Rgba, TextAlign};
use crate::palette::{ACCENT, BACKGROUND, HIGHLIGHT, WALL_COLOUR, WHITE};

const DIMMED: Rgba = Rgba::new(BACKGROUND, 0.78);
const TITLE_FONT: Font = Font {
    size: 52,
    bold: true,
};
const LINE_FONT: Font = Font {
    size: 18,
    bold: false,
};
const BUTTON_FONT: Font = Font {
    size: 18,
    bold: true,
};
/// Baselines of the title and the first line, for a single line; more lines move both up.
const TITLE_Y: f64 = 214.0;
const FIRST_LINE_Y: f64 = 248.0;
const LINE_HEIGHT: f64 = 24.0;

/// The end screen over the dimmed game.
pub fn draw_end_screen(canvas: &mut dyn Canvas, text: &EndScreen) {
    let centre_x = VIEW_WIDTH / 2.0;
    canvas.set_fill(&DIMMED.into());
    canvas.fill_rect(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT);

    let raise = (text.lines.len() as f64 - 1.0) * LINE_HEIGHT / 2.0;
    canvas.set_text_align(TextAlign::Centre);
    canvas.set_fill(&text.title_colour.into());
    canvas.set_font(TITLE_FONT);
    canvas.fill_text(text.title, centre_x, TITLE_Y - raise);
    canvas.set_fill(&WALL_COLOUR.into());
    canvas.set_font(LINE_FONT);
    for (i, line) in text.lines.iter().enumerate() {
        canvas.fill_text(
            line,
            centre_x,
            FIRST_LINE_Y - raise + i as f64 * LINE_HEIGHT,
        );
    }

    let button = RETRY_BUTTON;
    canvas.set_fill(&ACCENT.into());
    canvas.fill_rect(button.x, button.y, button.width, button.height);
    canvas.set_stroke(&HIGHLIGHT.into());
    canvas.set_line_width(2.5);
    canvas.stroke_rect(button.x, button.y, button.width, button.height);
    canvas.set_fill(&WHITE.into());
    canvas.set_font(BUTTON_FONT);
    canvas.fill_text(text.button, centre_x, button.y + 29.0);
    canvas.set_text_align(TextAlign::Left);
}
