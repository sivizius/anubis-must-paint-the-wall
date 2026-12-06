//! How a game ends, what happens on the way (events), and the end screen.

use crate::colour::Rgb;
use crate::day::time_of_day_phrase;

/// Why the game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The whole wall is painted.
    Won,
    /// The cat knocked over the bucket.
    Bucket,
    /// The day ended before the wall was finished.
    Night,
}

/// Something that happened during a step, for sounds and vibration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    CatWokeUp,
    CatPickedUp,
    CatInBed,
    PettingStarted,
    PettingStopped,
    BucketKnockedOver,
    LadderGrabbed,
    LadderReleased,
    ClimbingStarted,
    ClimbingStopped,
    /// The game ended; the browser should release a held pointer.
    GameOver(Outcome),
}

/// Formats seconds as `mm:ss.s`, like `formatTime` in the JavaScript version.
pub fn format_time(seconds: f64) -> String {
    let minutes = (seconds / 60.0).floor();
    format!("{minutes:02}:{:0>4}", to_fixed_1(seconds % 60.0))
}

/// `Number.prototype.toFixed(1)`: like Rust's formatting, but exact halves round up, not to even.
fn to_fixed_1(value: f64) -> String {
    // Only multiples of 1/4 can be exact halves of a tenth (x.x5), as 1/20 is not a binary fraction.
    let quarters = value * 4.0;
    if quarters.fract() == 0.0 && quarters % 2.0 != 0.0 {
        let tenths = (value * 10.0 + 0.5).floor();
        return format!("{:.1}", tenths / 10.0);
    }
    format!("{value:.1}")
}

/// Colours of the end screen's title.
const WON_COLOUR: Rgb = Rgb::hex("#facc15");
const NIGHT_COLOUR: Rgb = Rgb::hex("#a78bfa");
const DANGER_COLOUR: Rgb = Rgb::hex("#ef4444");

/// What the end screen says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndScreen {
    pub title: &'static str,
    pub title_colour: Rgb,
    pub lines: Vec<String>,
    /// Label of the button that restarts the game.
    pub button: &'static str,
}

impl EndScreen {
    /// The end screen for `outcome`, after `elapsed` seconds, at time of day `day_progress`.
    pub fn new(outcome: Outcome, elapsed: f64, day_progress: f64, painted_percent: u32) -> Self {
        let time = format_time(elapsed);
        match outcome {
            Outcome::Won => Self {
                title: "WALL PAINTED!",
                title_colour: WON_COLOUR,
                lines: vec![
                    format!(
                        "Anubis finished {}, after {time}.",
                        time_of_day_phrase(day_progress)
                    ),
                    "Ra smiles upon your work.".into(),
                ],
                button: "Play Again",
            },
            Outcome::Night => Self {
                title: "NIGHT HAS FALLEN",
                title_colour: NIGHT_COLOUR,
                lines: vec![
                    "Ra's solar barque has sailed into the underworld,".into(),
                    format!(
                        "and only {}% of the wall is painted.",
                        painted_percent.min(99)
                    ),
                ],
                button: "Try Again",
            },
            Outcome::Bucket => Self {
                title: "GAME OVER",
                title_colour: DANGER_COLOUR,
                lines: vec![format!("The cat knocked over your paint bucket! ({time})")],
                button: "Try Again",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_minutes_and_seconds_with_one_decimal() {
        assert_eq!(format_time(0.0), "00:00.0");
        assert_eq!(format_time(5.0), "00:05.0");
        assert_eq!(format_time(75.5), "01:15.5");
        assert_eq!(
            format_time(299.99),
            "04:60.0",
            "like toFixed in the JavaScript version"
        );
        assert_eq!(format_time(600.0), "10:00.0");
    }

    #[test]
    fn rounds_halves_up_like_to_fixed() {
        assert_eq!(format_time(0.25), "00:00.3");
        assert_eq!(format_time(0.75), "00:00.8");
        // Not exact halves: the nearest doubles lie a little above, so both round up.
        assert_eq!(format_time(2.45), "00:02.5");
        assert_eq!(format_time(1.05), "00:01.1");
    }

    #[test]
    fn describes_each_outcome() {
        let won = EndScreen::new(Outcome::Won, 75.5, 0.3, 100);
        assert_eq!(won.title, "WALL PAINTED!");
        assert_eq!(
            won.lines[0],
            "Anubis finished in the morning, after 01:15.5."
        );
        assert_eq!(won.button, "Play Again");

        let night = EndScreen::new(Outcome::Night, 300.0, 1.0, 100);
        assert_eq!(night.title, "NIGHT HAS FALLEN");
        assert_eq!(night.lines[1], "and only 99% of the wall is painted.");

        let bucket = EndScreen::new(Outcome::Bucket, 12.0, 0.04, 3);
        assert_eq!(bucket.title, "GAME OVER");
        assert_eq!(
            bucket.lines,
            ["The cat knocked over your paint bucket! (00:12.0)"]
        );
        assert_eq!(bucket.button, "Try Again");
    }
}
