//! What a player shares from the end screen: a short, good-humoured line about
//! how the day went. The browser adds the link to the game.

use crate::day::time_of_day_phrase;
use crate::outcome::Outcome;
use crate::paint::PaintId;

/// Where the game is played; shared along with the text.
pub const GAME_URL: &str = "https://sivizius.github.io/anubis-must-paint-the-wall/";
/// The title of a shared result.
pub const SHARE_TITLE: &str = "Anubis MUST Paint the Wall";

/// How a day ended, as far as sharing it is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayResult {
    pub outcome: Outcome,
    pub paint: PaintId,
    /// Seconds of the day that had passed.
    pub elapsed: f64,
    /// The time of day, from 0 (before sunrise) to 1 (deep night).
    pub day_progress: f64,
    pub painted_percent: u32,
    /// Whether Ra halted the sun during the game.
    pub ras_help: bool,
}

/// Formats seconds as `mm:ss`, rounded down: shared results need no tenths.
pub fn format_minutes_and_seconds(seconds: f64) -> String {
    let whole_seconds = seconds.max(0.0).floor() as u64;
    format!("{:02}:{:02}", whole_seconds / 60, whole_seconds % 60)
}

/// How the wall looks in the paint, after "painted": "blue", "as a trans pride flag", ….
pub fn painted_phrase(paint: PaintId) -> String {
    match paint {
        PaintId::TransFlag => "as a trans pride flag".into(),
        PaintId::Custom => "in a colour all of his own".into(),
        solid => solid.info().name.to_lowercase(),
    }
}

impl DayResult {
    /// The text to share, without the link.
    pub fn share_text(&self) -> String {
        let time = format_minutes_and_seconds(self.elapsed);
        let painted = painted_phrase(self.paint);
        match self.outcome {
            Outcome::Won if self.ras_help => format!(
                "Anubis painted the wall {painted} {}, after {time}, and Ra held the sun for him! ☀️",
                time_of_day_phrase(self.day_progress)
            ),
            Outcome::Won => format!(
                "Anubis painted the wall {painted} {}, after {time}! 🎨",
                time_of_day_phrase(self.day_progress)
            ),
            Outcome::Night => format!(
                "Night fell with {}% of Anubis' wall painted {painted}. Ra's solar barque waits for no jackal! 🌙",
                self.painted_percent.min(99)
            ),
            Outcome::Bucket => format!(
                "The cat knocked over Anubis' paint bucket after {time}, with {}% of the wall painted. It regrets nothing! 🐈",
                self.painted_percent.min(99)
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(outcome: Outcome, paint: PaintId) -> DayResult {
        DayResult {
            outcome,
            paint,
            elapsed: 192.7,
            day_progress: 0.6,
            painted_percent: 87,
            ras_help: false,
        }
    }

    #[test]
    fn times_are_minutes_and_whole_seconds() {
        assert_eq!(format_minutes_and_seconds(0.0), "00:00");
        assert_eq!(format_minutes_and_seconds(192.7), "03:12");
        assert_eq!(format_minutes_and_seconds(599.99), "09:59");
        assert_eq!(format_minutes_and_seconds(-1.0), "00:00");
    }

    #[test]
    fn a_painted_wall_tells_the_paint_and_the_time() {
        assert_eq!(
            result(Outcome::Won, PaintId::TransFlag).share_text(),
            "Anubis painted the wall as a trans pride flag in the afternoon, after 03:12! 🎨"
        );
        assert_eq!(
            result(Outcome::Won, PaintId::Blue).share_text(),
            "Anubis painted the wall blue in the afternoon, after 03:12! 🎨"
        );
        assert_eq!(
            result(Outcome::Won, PaintId::Custom).share_text(),
            "Anubis painted the wall in a colour all of his own in the afternoon, after 03:12! 🎨"
        );
    }

    #[test]
    fn ra_is_thanked_for_his_help() {
        let helped = DayResult {
            ras_help: true,
            ..result(Outcome::Won, PaintId::Pink)
        };
        assert_eq!(
            helped.share_text(),
            "Anubis painted the wall pink in the afternoon, after 03:12, and Ra held the sun for him! ☀️"
        );
    }

    #[test]
    fn the_other_endings_are_good_humoured() {
        assert_eq!(
            result(Outcome::Night, PaintId::TransFlag).share_text(),
            "Night fell with 87% of Anubis' wall painted as a trans pride flag. Ra's solar barque waits for no jackal! 🌙"
        );
        assert_eq!(
            result(Outcome::Bucket, PaintId::Green).share_text(),
            "The cat knocked over Anubis' paint bucket after 03:12, with 87% of the wall painted. It regrets nothing! 🐈"
        );
    }

    #[test]
    fn an_unfinished_wall_is_never_called_complete() {
        let almost = DayResult {
            painted_percent: 100,
            ..result(Outcome::Night, PaintId::Red)
        };
        assert!(
            almost
                .share_text()
                .contains("99% of Anubis' wall painted red")
        );
    }
}
