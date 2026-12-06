//! The day cycle: how the sky, the sun and the moon look at a time of day.
//!
//! The time of day is a fraction from 0 (before sunrise) to 1 (deep night, the
//! game is over). All numbers match the JavaScript version.

use crate::colour::Rgb;
use crate::layout::{HORIZON_Y, SKY_ARC_FROM_X, SKY_ARC_HEIGHT, SKY_ARC_TO_X};

/// Sunrise and sunset, as fractions of the day.
pub const SUN_RISE: f64 = 0.05;
pub const SUN_SET: f64 = 0.8;
/// The moon rises late and climbs slowly: it clears the pyramids in the last part of the night.
pub const MOON_RISE: f64 = 0.84;
pub const MOON_SPEED: f64 = 1.0 / 1.2;

/// The colour the landscape fades towards at night.
pub const NIGHT_TINT: Rgb = Rgb::hex("#0b1026");

/// The sky at one time of day. `light` dims the landscape and the room; `stars` is their visibility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub top: Rgb,
    pub bottom: Rgb,
    pub light: f64,
    pub stars: f64,
}

struct Keyframe {
    at: f64,
    sky: Sky,
}

const fn keyframe(at: f64, top: &str, bottom: &str, light: f64, stars: f64) -> Keyframe {
    Keyframe {
        at,
        sky: Sky {
            top: Rgb::hex(top),
            bottom: Rgb::hex(bottom),
            light,
            stars,
        },
    }
}

/// The sky over the day; colours and light are interpolated in between.
const SKY_KEYFRAMES: [Keyframe; 9] = [
    keyframe(0.0, "#0f172a", "#4c1d95", 0.3, 0.8), // before dawn
    keyframe(0.04, "#1e3a8a", "#fb923c", 0.55, 0.3), // dawn
    keyframe(0.1, "#0ea5e9", "#fde68a", 0.9, 0.0), // morning
    keyframe(0.2, "#38bdf8", "#bae6fd", 1.0, 0.0), // day
    keyframe(0.68, "#38bdf8", "#bae6fd", 1.0, 0.0),
    keyframe(0.76, "#fb923c", "#fde047", 0.8, 0.0), // sunset
    keyframe(0.82, "#6d28d9", "#f472b6", 0.5, 0.2), // dusk
    keyframe(0.88, "#0b1026", "#1e1b4b", 0.25, 0.9), // night
    keyframe(1.0, "#020617", "#0f172a", 0.2, 1.0),
];

/// The sky at time of day `t`.
pub fn sky_at(t: f64) -> Sky {
    // Same as the JavaScript version: the first keyframe at or after t, else the first one.
    let Some(next) = SKY_KEYFRAMES.iter().position(|frame| frame.at >= t) else {
        return SKY_KEYFRAMES[0].sky;
    };
    if next == 0 {
        return SKY_KEYFRAMES[0].sky;
    }
    let a = &SKY_KEYFRAMES[next - 1];
    let b = &SKY_KEYFRAMES[next];
    let f = (t - a.at) / (b.at - a.at);
    Sky {
        top: a.sky.top.mix(b.sky.top, f),
        bottom: a.sky.bottom.mix(b.sky.bottom, f),
        light: a.sky.light + (b.sky.light - a.sky.light) * f,
        stars: a.sky.stars + (b.sky.stars - a.sky.stars) * f,
    }
}

/// A landscape colour in the given light.
pub fn lit(colour: Rgb, light: f64) -> Rgb {
    colour.mix(NIGHT_TINT, (1.0 - light) * 0.85)
}

/// A position on the sky arc, in view coordinates; `elevation` is 0 at the horizon, 1 at the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyPosition {
    pub x: f64,
    pub y: f64,
    pub elevation: f64,
}

/// Position on the arc for `s` from 0 (rising) to 1 (setting), or `None` below the horizon.
pub fn sky_arc_position(s: f64) -> Option<SkyPosition> {
    if s <= 0.0 || s >= 1.0 {
        return None;
    }
    let elevation = (core::f64::consts::PI * s).sin();
    Some(SkyPosition {
        x: SKY_ARC_FROM_X + (SKY_ARC_TO_X - SKY_ARC_FROM_X) * s,
        y: HORIZON_Y - SKY_ARC_HEIGHT * elevation,
        elevation,
    })
}

/// Where the sun is at time of day `t`, if it is up.
pub fn sun_position(t: f64) -> Option<SkyPosition> {
    sky_arc_position((t - SUN_RISE) / (SUN_SET - SUN_RISE))
}

/// Where the moon is at time of day `t`, if it is up.
pub fn moon_position(t: f64) -> Option<SkyPosition> {
    sky_arc_position((t - MOON_RISE) * MOON_SPEED)
}

/// How the end screen describes the time of day.
pub fn time_of_day_phrase(t: f64) -> &'static str {
    match t {
        t if t < 0.12 => "at dawn",
        t if t < 0.4 => "in the morning",
        t if t < 0.55 => "around noon",
        t if t < 0.72 => "in the afternoon",
        t if t < 0.8 => "at sunset",
        _ => "at dusk",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{WALL, WINDOWS};

    #[test]
    fn light_and_stars_over_the_day() {
        assert!(
            sky_at(0.0).light < 0.5 && sky_at(0.0).stars > 0.5,
            "night before dawn"
        );
        assert_eq!(sky_at(0.5).light, 1.0, "full daylight at noon");
        assert_eq!(sky_at(0.5).stars, 0.0);
        assert!(
            sky_at(0.99).light < 0.3 && sky_at(0.99).stars > 0.9,
            "night at the end"
        );
    }

    #[test]
    fn sky_colours_match_the_javascript_version() {
        // skyAt(0.3).top in game.js is "#38bdf8" (between two equal keyframes).
        assert_eq!(sky_at(0.3).top.to_string(), "#38bdf8");
        // Half way between dawn (0.04) and morning (0.1).
        let sky = sky_at(0.07);
        assert_eq!(sky.top, Rgb::hex("#1e3a8a").mix(Rgb::hex("#0ea5e9"), 0.5));
    }

    #[test]
    fn time_of_day_phrases() {
        let phrases: Vec<_> = [0.05, 0.3, 0.5, 0.6, 0.75, 0.82]
            .map(time_of_day_phrase)
            .into();
        assert_eq!(
            phrases,
            [
                "at dawn",
                "in the morning",
                "around noon",
                "in the afternoon",
                "at sunset",
                "at dusk"
            ]
        );
    }

    /// Which windows show a point of the sky.
    fn windows_showing(p: SkyPosition) -> Vec<usize> {
        WINDOWS
            .iter()
            .enumerate()
            .filter(|(_, w)| {
                p.x >= WALL.x + w.x
                    && p.x <= WALL.x + w.right()
                    && p.y >= WALL.y + w.y
                    && p.y <= HORIZON_Y
            })
            .map(|(i, _)| i)
            .collect()
    }

    #[test]
    fn one_sun_seen_through_at_most_one_window() {
        let mut seen_in = [false; 2];
        for step in 0..=500 {
            let Some(sun) = sun_position(f64::from(step) / 500.0) else {
                continue;
            };
            let windows = windows_showing(sun);
            assert!(windows.len() <= 1);
            for w in windows {
                seen_in[w] = true;
            }
        }
        assert_eq!(
            seen_in,
            [true, true],
            "rises in the left window, sets in the right one"
        );
    }

    #[test]
    fn the_moon_shows_at_the_end_of_the_night() {
        assert_eq!(moon_position(0.5), None);
        assert_eq!(windows_showing(moon_position(0.99).unwrap()), vec![0]);
    }

    #[test]
    fn landscape_darkens_at_night() {
        let sand = Rgb::hex("#eab308");
        assert_eq!(lit(sand, 1.0), sand);
        assert_ne!(lit(sand, 0.2), sand);
    }
}
