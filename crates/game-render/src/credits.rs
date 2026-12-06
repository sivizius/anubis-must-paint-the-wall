//! The credits panel: where the music and the sounds come from (see `CREDITS.md`).

use game_core::layout::{Rect, VIEW_HEIGHT, VIEW_WIDTH};

use crate::canvas::{Canvas, Font, Rgba, TextAlign};
use crate::palette::{BACKGROUND, BRIGHT_GOLD, HIGHLIGHT, WALL_COLOUR, WHITE};

/// A heading and its lines.
pub struct CreditsSection {
    pub heading: &'static str,
    pub lines: &'static [&'static str],
}

/// Every source of music and sound, as in `CREDITS.md`.
pub const CREDITS: [CreditsSection; 4] = [
    CreditsSection {
        heading: "Music",
        lines: &[
            "Melodies after Edward William Lane, Manners and Customs of the Modern Egyptians",
            "(1836), and Giuseppe Verdi, Aida (1871), Triumphal March; public domain.",
            "Transcribed by hand and synthesised in the game.",
        ],
    },
    CreditsSection {
        heading: "Cat sounds (Wikimedia Commons)",
        lines: &[
            "Meows by freemaster2, George Miquilena and Tsester (CC0 1.0) and Heismark",
            "(public domain); purr by Insanejeff (public domain).",
        ],
    },
    CreditsSection {
        heading: "Sound effects",
        lines: &["Footsteps, ladder knocks and creaks by Kenney (www.kenney.nl), CC0 1.0."],
    },
    CreditsSection {
        heading: "The game",
        lines: &["Licensed under the EUPL-1.2. Sources, authors and changes: CREDITS.md."],
    },
];

/// How to close the panel, and the sound switches.
pub const CREDITS_HINT: &str = "M: music on/off · N: sound effects on/off · I or click: close";

/// The panel, in the middle of the view.
pub const CREDITS_PANEL: Rect = Rect::new(70.0, 52.0, 660.0, 346.0);

const DIMMED: Rgba = Rgba::new(BACKGROUND, 0.6);
const PANEL_FILL: Rgba = Rgba::new(BACKGROUND, 0.92);
const TITLE_FONT: Font = Font {
    size: 26,
    bold: true,
};
const HEADING_FONT: Font = Font {
    size: 15,
    bold: true,
};
const LINE_FONT: Font = Font {
    size: 14,
    bold: false,
};
const PADDING: f64 = 24.0;
const TITLE_HEIGHT: f64 = 44.0;
const HEADING_HEIGHT: f64 = 20.0;
const LINE_HEIGHT: f64 = 18.0;
const SECTION_GAP: f64 = 10.0;

/// The credits over the dimmed game.
pub fn draw_credits(canvas: &mut dyn Canvas) {
    let panel = CREDITS_PANEL;
    canvas.set_fill(&DIMMED.into());
    canvas.fill_rect(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT);
    canvas.set_fill(&PANEL_FILL.into());
    canvas.fill_rect(panel.x, panel.y, panel.width, panel.height);
    canvas.set_stroke(&HIGHLIGHT.into());
    canvas.set_line_width(2.0);
    canvas.stroke_rect(panel.x, panel.y, panel.width, panel.height);

    let left = panel.x + PADDING;
    let mut y = panel.y + PADDING + 16.0;
    canvas.set_text_align(TextAlign::Left);
    canvas.set_fill(&BRIGHT_GOLD.into());
    canvas.set_font(TITLE_FONT);
    canvas.fill_text("Credits", left, y);
    y += TITLE_HEIGHT - 6.0;

    for section in &CREDITS {
        canvas.set_fill(&WHITE.into());
        canvas.set_font(HEADING_FONT);
        canvas.fill_text(section.heading, left, y);
        y += HEADING_HEIGHT;
        canvas.set_fill(&WALL_COLOUR.into());
        canvas.set_font(LINE_FONT);
        for line in section.lines {
            canvas.fill_text(line, left, y);
            y += LINE_HEIGHT;
        }
        y += SECTION_GAP;
    }

    canvas.set_fill(&HIGHLIGHT.into());
    canvas.set_font(LINE_FONT);
    canvas.set_text_align(TextAlign::Centre);
    canvas.fill_text(
        CREDITS_HINT,
        panel.x + panel.width / 2.0,
        panel.bottom() - PADDING + 6.0,
    );
    canvas.set_text_align(TextAlign::Left);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockCanvas;

    /// Roughly the longest line that fits, at about half an em per character.
    const MAX_LINE_CHARACTERS: usize = 86;

    #[test]
    fn names_every_source() {
        let text: String = CREDITS
            .iter()
            .flat_map(|section| section.lines.iter())
            .copied()
            .collect();
        for name in [
            "Lane",
            "Verdi",
            "freemaster2",
            "George Miquilena",
            "Tsester",
            "Heismark",
            "Insanejeff",
            "Kenney",
        ] {
            assert!(text.contains(name), "{name} is missing");
        }
    }

    #[test]
    fn fits_into_the_panel() {
        let mut canvas = MockCanvas::new();
        draw_credits(&mut canvas);
        let texts = canvas.texts();
        assert_eq!(texts[0], "Credits");
        assert_eq!(texts.last(), Some(&CREDITS_HINT));
        let last_line = canvas
            .draws
            .iter()
            .rev()
            .filter(|draw| draw.text.is_some())
            .nth(1)
            .expect("lines are drawn");
        assert!(
            last_line.bounds.y < CREDITS_PANEL.bottom() - 2.0 * PADDING,
            "the last line ends above the hint"
        );
        for line in CREDITS.iter().flat_map(|section| section.lines.iter()) {
            assert!(line.chars().count() <= MAX_LINE_CHARACTERS, "{line}");
        }
    }
}
