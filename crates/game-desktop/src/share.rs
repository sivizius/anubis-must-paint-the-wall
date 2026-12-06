//! Sharing the result from the end screen: on the desktop, the text and the
//! link are copied to the clipboard, and the button says "Copied!" for a moment,
//! like the browser version where it cannot open a share sheet.

use game_core::{DayResult, GAME_URL};
use game_render::ShareButton;

/// How long the share button says "Copied!", in milliseconds.
const COPIED_SHOWN_FOR: f64 = 2000.0;

/// The text with the link, for the clipboard.
pub fn text_with_link(result: &DayResult) -> String {
    format!("{}\n{GAME_URL}", result.share_text())
}

/// Whether the result can be copied, and when it last was.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sharing {
    /// Whether there is a clipboard; without one the share button is hidden.
    pub available: bool,
    /// When the result was last copied (milliseconds).
    copied_at: Option<f64>,
}

impl Sharing {
    pub fn new(available: bool) -> Self {
        Self {
            available,
            copied_at: None,
        }
    }

    /// The result was copied at `now` (milliseconds).
    pub fn copied(&mut self, now: f64) {
        self.copied_at = Some(now);
    }

    /// How the end screen shows the share button at `now` (milliseconds).
    pub fn button(&self, now: f64) -> ShareButton {
        let copied_recently = self
            .copied_at
            .is_some_and(|copied_at| now - copied_at < COPIED_SHOWN_FOR);
        if !self.available {
            ShareButton::Hidden
        } else if copied_recently {
            ShareButton::Copied
        } else {
            ShareButton::Share
        }
    }
}

#[cfg(test)]
mod tests {
    use game_core::{Outcome, PaintId};

    use super::*;

    #[test]
    fn the_button_says_copied_for_a_moment() {
        let mut sharing = Sharing::new(true);
        assert_eq!(sharing.button(0.0), ShareButton::Share);
        sharing.copied(1000.0);
        assert_eq!(sharing.button(2500.0), ShareButton::Copied);
        assert_eq!(sharing.button(3000.0), ShareButton::Share);
    }

    #[test]
    fn without_a_clipboard_there_is_no_button() {
        assert_eq!(Sharing::new(false).button(0.0), ShareButton::Hidden);
    }

    #[test]
    fn the_text_ends_with_the_link() {
        let result = DayResult {
            outcome: Outcome::Won,
            paint: PaintId::Blue,
            elapsed: 75.0,
            day_progress: 0.3,
            painted_percent: 100,
            ras_help: false,
        };
        let text = text_with_link(&result);
        assert!(text.starts_with("Anubis painted the wall blue"));
        assert!(text.ends_with(&format!("\n{GAME_URL}")));
    }
}
