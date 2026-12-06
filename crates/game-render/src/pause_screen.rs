//! The screen shown while the game is paused: the scene stands still, dimmed,
//! with "PAUSED" and how to go on.

use game_core::layout::{VIEW_HEIGHT, VIEW_WIDTH};

use crate::canvas::{Canvas, Font, Rgba, TextAlign};
use crate::palette::{BACKGROUND, BRIGHT_GOLD, WALL_COLOUR};

/// Dimmer than the scene, but less than the end screen: the game is only waiting.
const DIMMED: Rgba = Rgba::new(BACKGROUND, 0.6);
const TITLE_FONT: Font = Font {
    size: 52,
    bold: true,
};
const LINE_FONT: Font = Font {
    size: 18,
    bold: false,
};
pub const PAUSED_TITLE: &str = "PAUSED";
/// How to go on, line by line.
pub const HOW_TO_CONTINUE: [&str; 2] = [
    "Press P or Esc, or Start on a gamepad,",
    "or click or tap anywhere to continue.",
];
/// Baselines of the title and the first line.
const TITLE_Y: f64 = 200.0;
const FIRST_LINE_Y: f64 = 244.0;
const LINE_HEIGHT: f64 = 24.0;

/// The pause screen over the dimmed game.
pub fn draw_pause_screen(canvas: &mut dyn Canvas) {
    let centre_x = VIEW_WIDTH / 2.0;
    canvas.set_fill(&DIMMED.into());
    canvas.fill_rect(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT);

    canvas.set_text_align(TextAlign::Centre);
    canvas.set_fill(&BRIGHT_GOLD.into());
    canvas.set_font(TITLE_FONT);
    canvas.fill_text(PAUSED_TITLE, centre_x, TITLE_Y);
    canvas.set_fill(&WALL_COLOUR.into());
    canvas.set_font(LINE_FONT);
    for (i, line) in HOW_TO_CONTINUE.iter().enumerate() {
        canvas.fill_text(line, centre_x, FIRST_LINE_Y + i as f64 * LINE_HEIGHT);
    }
    canvas.set_text_align(TextAlign::Left);
}
