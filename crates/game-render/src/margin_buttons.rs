//! The buttons in the left margin, beside the wall: music, sound effects and
//! vibration on or off, and the credits.

use core::f64::consts::{FRAC_PI_4, TAU};

use game_core::layout::{Rect, WALL};

use crate::canvas::{Canvas, Font, Rgba, TextAlign};
use crate::palette::{BACKGROUND, DANGER, WHITE};
use crate::shapes::fill_ellipse;

/// A button in the left margin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarginButton {
    Music,
    Effects,
    Vibration,
    Credits,
}

impl MarginButton {
    /// The buttons, from top to bottom: the switches first, then the credits.
    pub const ALL: [Self; 4] = [Self::Music, Self::Effects, Self::Vibration, Self::Credits];

    /// Where the button is drawn.
    pub fn rect(self) -> Rect {
        let index = Self::ALL.iter().position(|&button| button == self);
        slot_rect(index.unwrap_or(0))
    }

    /// The area that reacts to clicks and taps: the whole margin's width, and half the gaps.
    pub fn hit_rect(self) -> Rect {
        let rect = self.rect();
        let pad = BUTTON_GAP / 2.0;
        Rect::new(0.0, rect.y - pad, WALL.x, rect.height + 2.0 * pad)
    }

    /// The button at view position (`x`, `y`), if any.
    pub fn at(x: f64, y: f64) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|button| button.hit_rect().contains(x, y))
    }
}

/// Which sounds, and whether vibration, are switched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundSwitches {
    pub music: bool,
    pub effects: bool,
    /// Phone vibration and gamepad rumble.
    pub vibration: bool,
}

impl Default for SoundSwitches {
    /// All on.
    fn default() -> Self {
        Self {
            music: true,
            effects: true,
            vibration: true,
        }
    }
}

/// The n-th place in the column of buttons.
fn slot_rect(index: usize) -> Rect {
    let top = BUTTONS_TOP + index as f64 * (BUTTON_SIZE + BUTTON_GAP);
    Rect::new((WALL.x - BUTTON_SIZE) / 2.0, top, BUTTON_SIZE, BUTTON_SIZE)
}

/// The column has room for this many buttons above the torch.
#[cfg(test)]
const BUTTON_SLOTS: usize = 4;
const BUTTON_SIZE: f64 = 26.0;
const BUTTON_GAP: f64 = 8.0;
/// The size the symbols are designed at.
const SYMBOL_SIZE: f64 = 28.0;
/// Top of the first button: a little below the top of the wall.
const BUTTONS_TOP: f64 = WALL.y + 12.0;
const BUTTON_FILL: Rgba = Rgba::new(BACKGROUND, 0.55);
const BUTTON_OUTLINE: Rgba = Rgba::new(WHITE, 0.5);
/// How a switched-off symbol is dimmed.
const OFF_ALPHA: f64 = 0.45;
const INFO_FONT: Font = Font {
    size: 18,
    bold: true,
};

/// The three buttons; the switches decide whether music and effects are shown as on or off.
pub fn draw_margin_buttons(canvas: &mut dyn Canvas, switches: SoundSwitches) {
    for button in MarginButton::ALL {
        let rect = button.rect();
        draw_button_frame(canvas, rect);
        // The symbols are drawn on a square of `SYMBOL_SIZE`, scaled to the button.
        let symbol_rect = Rect::new(0.0, 0.0, SYMBOL_SIZE, SYMBOL_SIZE);
        canvas.save();
        canvas.translate(rect.x, rect.y);
        canvas.scale(rect.width / SYMBOL_SIZE, rect.height / SYMBOL_SIZE);
        match button {
            MarginButton::Music => {
                draw_switch(canvas, symbol_rect, switches.music, draw_music_symbol)
            }
            MarginButton::Effects => {
                draw_switch(canvas, symbol_rect, switches.effects, draw_speaker_symbol);
            }
            MarginButton::Vibration => {
                draw_switch(
                    canvas,
                    symbol_rect,
                    switches.vibration,
                    draw_vibration_symbol,
                );
            }
            MarginButton::Credits => draw_info_symbol(canvas, symbol_rect),
        }
        canvas.restore();
    }
}

fn draw_button_frame(canvas: &mut dyn Canvas, rect: Rect) {
    canvas.set_fill(&BUTTON_FILL.into());
    canvas.fill_rect(rect.x, rect.y, rect.width, rect.height);
    canvas.set_stroke(&BUTTON_OUTLINE.into());
    canvas.set_line_width(1.5);
    canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height);
}

/// A symbol, dimmed and struck through when its switch is off.
fn draw_switch(canvas: &mut dyn Canvas, rect: Rect, on: bool, symbol: fn(&mut dyn Canvas, Rect)) {
    canvas.save();
    if !on {
        canvas.set_global_alpha(OFF_ALPHA);
    }
    symbol(canvas, rect);
    canvas.restore();
    if !on {
        draw_strike_through(canvas, rect);
    }
}

/// A phone between two pairs of short arcs, the usual sign for vibration.
fn draw_vibration_symbol(canvas: &mut dyn Canvas, rect: Rect) {
    let (x, y) = (rect.x, rect.y);
    canvas.set_stroke(&WHITE.into());
    canvas.set_line_width(1.8);
    canvas.stroke_rect(x + 10.0, y + 6.0, 8.0, 16.0); // the phone
    canvas.begin_path();
    canvas.move_to(x + 12.5, y + 19.0); // its button
    canvas.line_to(x + 15.5, y + 19.0);
    canvas.stroke();
    for (centre, direction) in [(x + 10.0, -1.0), (x + 18.0, 1.0)] {
        let (start, end) = if direction < 0.0 {
            (TAU / 2.0 - FRAC_PI_4, TAU / 2.0 + FRAC_PI_4)
        } else {
            (-FRAC_PI_4, FRAC_PI_4)
        };
        for radius in [4.0, 7.0] {
            canvas.begin_path();
            canvas.arc(centre, y + 14.0, radius, start, end, false);
            canvas.stroke();
        }
    }
}

/// Two beamed quavers.
fn draw_music_symbol(canvas: &mut dyn Canvas, rect: Rect) {
    let (x, y) = (rect.x, rect.y);
    canvas.set_fill(&WHITE.into());
    canvas.set_stroke(&WHITE.into());
    fill_ellipse(canvas, x + 9.0, y + 20.0, 3.5, 2.6);
    fill_ellipse(canvas, x + 19.0, y + 18.0, 3.5, 2.6);
    canvas.set_line_width(1.8);
    canvas.begin_path();
    canvas.move_to(x + 12.2, y + 19.5);
    canvas.line_to(x + 12.2, y + 8.0);
    canvas.move_to(x + 22.2, y + 17.5);
    canvas.line_to(x + 22.2, y + 6.0);
    canvas.stroke();
    canvas.set_line_width(3.0);
    canvas.begin_path();
    canvas.move_to(x + 12.2, y + 8.0);
    canvas.line_to(x + 22.2, y + 6.0);
    canvas.stroke();
}

/// A loudspeaker with two sound waves.
fn draw_speaker_symbol(canvas: &mut dyn Canvas, rect: Rect) {
    let (x, y) = (rect.x, rect.y);
    let centre_y = y + rect.height / 2.0;
    canvas.set_fill(&WHITE.into());
    canvas.begin_path();
    canvas.move_to(x + 5.0, centre_y - 4.0);
    canvas.line_to(x + 9.0, centre_y - 4.0);
    canvas.line_to(x + 15.0, centre_y - 9.0);
    canvas.line_to(x + 15.0, centre_y + 9.0);
    canvas.line_to(x + 9.0, centre_y + 4.0);
    canvas.line_to(x + 5.0, centre_y + 4.0);
    canvas.close_path();
    canvas.fill();
    canvas.set_stroke(&WHITE.into());
    canvas.set_line_width(1.8);
    for radius in [5.0, 9.0] {
        canvas.begin_path();
        canvas.arc(x + 14.0, centre_y, radius, -FRAC_PI_4, FRAC_PI_4, false);
        canvas.stroke();
    }
}

/// An "i" in a circle.
fn draw_info_symbol(canvas: &mut dyn Canvas, rect: Rect) {
    let centre_x = rect.x + rect.width / 2.0;
    let centre_y = rect.y + rect.height / 2.0;
    canvas.set_stroke(&WHITE.into());
    canvas.set_line_width(1.8);
    canvas.begin_path();
    canvas.arc(centre_x, centre_y, 9.5, 0.0, TAU, false);
    canvas.stroke();
    canvas.set_fill(&WHITE.into());
    canvas.set_font(INFO_FONT);
    canvas.set_text_align(TextAlign::Centre);
    canvas.fill_text("i", centre_x, centre_y + 6.5);
    canvas.set_text_align(TextAlign::Left);
}

/// A red line from the top left to the bottom right corner.
fn draw_strike_through(canvas: &mut dyn Canvas, rect: Rect) {
    let inset = 5.0;
    canvas.set_stroke(&DANGER.into());
    canvas.set_line_width(2.5);
    canvas.begin_path();
    canvas.move_to(rect.x + inset, rect.y + inset);
    canvas.line_to(rect.right() - inset, rect.bottom() - inset);
    canvas.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockCanvas;
    use crate::palette::DANGER;
    use game_core::layout::TORCHES;

    fn strike_throughs(canvas: &MockCanvas) -> usize {
        canvas
            .draws
            .iter()
            .filter(|draw| draw.paint == DANGER.into())
            .count()
    }

    #[test]
    fn the_buttons_sit_in_the_margin_above_the_torch() {
        assert!(MarginButton::ALL.len() <= BUTTON_SLOTS);
        for index in 0..BUTTON_SLOTS {
            let rect = slot_rect(index);
            assert!(rect.x > 0.0 && rect.right() < WALL.x, "{index}");
            assert!(rect.y > WALL.y && rect.bottom() < TORCHES[0].1 - 25.0);
        }
    }

    #[test]
    fn clicks_find_their_button() {
        for button in MarginButton::ALL {
            let rect = button.rect();
            let centre = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
            assert_eq!(MarginButton::at(centre.0, centre.1), Some(button));
            assert_eq!(
                MarginButton::at(2.0, rect.y),
                Some(button),
                "the margin's edge"
            );
        }
        assert_eq!(MarginButton::at(100.0, 70.0), None, "on the wall");
        assert_eq!(MarginButton::at(30.0, 20.0), None, "in the HUD");
    }

    #[test]
    fn switched_off_sounds_are_struck_through() {
        let mut canvas = MockCanvas::new();
        draw_margin_buttons(&mut canvas, SoundSwitches::default());
        assert_eq!(strike_throughs(&canvas), 0);
        assert_eq!(canvas.texts(), ["i"]);

        let mut canvas = MockCanvas::new();
        let off = SoundSwitches {
            music: false,
            effects: false,
            vibration: false,
        };
        draw_margin_buttons(&mut canvas, off);
        assert_eq!(strike_throughs(&canvas), 3);
        assert_eq!(canvas.saved_states(), 0);
    }
}
