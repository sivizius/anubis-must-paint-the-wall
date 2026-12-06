//! The screen shown once the game is over: why it ended, a button to play
//! again, and one to share the result.

use game_core::EndScreen;
use game_core::layout::{RETRY_BUTTON, Rect, SHARE_BUTTON, VIEW_HEIGHT, VIEW_WIDTH};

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
const SHARE_FONT: Font = Font {
    size: 16,
    bold: true,
};
/// The share button is quieter than the retry button: playing again comes first.
const SHARE_FILL: Rgba = Rgba::new(BACKGROUND, 0.7);
const BUTTON_OUTLINE_WIDTH: f64 = 2.5;
/// A label's baseline lies this many font sizes below the middle of its button.
const LABEL_DROP: f64 = 1.0 / 3.0;
/// Baselines of the title and the first line, for a single line; more lines move both up.
const TITLE_Y: f64 = 214.0;
const FIRST_LINE_Y: f64 = 248.0;
const LINE_HEIGHT: f64 = 24.0;

pub const SHARE_LABEL: &str = "Share";
/// Shown on the share button for a moment after the result was copied to the clipboard.
pub const COPIED_LABEL: &str = "Copied!";

/// The share button, as far as the platform supports sharing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShareButton {
    /// The platform can neither share nor copy.
    #[default]
    Hidden,
    Share,
    /// The result was just copied to the clipboard.
    Copied,
}

impl ShareButton {
    fn label(self) -> Option<&'static str> {
        match self {
            Self::Hidden => None,
            Self::Share => Some(SHARE_LABEL),
            Self::Copied => Some(COPIED_LABEL),
        }
    }
}

/// The end screen over the dimmed game.
pub fn draw_end_screen(canvas: &mut dyn Canvas, text: &EndScreen, share: ShareButton) {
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

    draw_button(
        canvas,
        RETRY_BUTTON,
        ACCENT.into(),
        BUTTON_FONT,
        text.button,
    );
    if let Some(label) = share.label() {
        draw_button(canvas, SHARE_BUTTON, SHARE_FILL, SHARE_FONT, label);
    }
    canvas.set_text_align(TextAlign::Left);
}

/// A button with its label in the middle (the text has to be aligned to the centre).
fn draw_button(canvas: &mut dyn Canvas, button: Rect, fill: Rgba, font: Font, label: &str) {
    canvas.set_fill(&fill.into());
    canvas.fill_rect(button.x, button.y, button.width, button.height);
    canvas.set_stroke(&HIGHLIGHT.into());
    canvas.set_line_width(BUTTON_OUTLINE_WIDTH);
    canvas.stroke_rect(button.x, button.y, button.width, button.height);
    canvas.set_fill(&WHITE.into());
    canvas.set_font(font);
    let middle = button.y + button.height / 2.0;
    let baseline = middle + f64::from(font.size) * LABEL_DROP;
    canvas.fill_text(label, button.x + button.width / 2.0, baseline);
}
