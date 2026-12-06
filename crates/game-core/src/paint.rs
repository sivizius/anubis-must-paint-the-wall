//! Paints to choose from, and the player's choice.
//!
//! A paint is either a single colour, or horizontal stripes across the wall:
//! the brush then picks the colour of the stripe it is painting on by itself.

use crate::colour::Rgb;
use crate::json::Json;
use crate::layout::{WALL, paint_swatch_hit_rect};

/// Identifies a paint; the names are the ones the JavaScript version stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaintId {
    TransFlag,
    Blue,
    Red,
    Orange,
    Yellow,
    Green,
    Purple,
    Pink,
    Custom,
}

impl PaintId {
    /// The name used in saved data, e.g. `"trans-flag"`.
    pub fn as_str(self) -> &'static str {
        self.info().key
    }

    /// The paint with the given saved name.
    pub fn from_key(key: &str) -> Option<Self> {
        PAINTS
            .iter()
            .find(|paint| paint.key == key)
            .map(|paint| paint.id)
    }

    /// Position in [`PAINTS`] (and of its swatch in the HUD).
    pub fn index(self) -> usize {
        PAINTS
            .iter()
            .position(|paint| paint.id == self)
            .expect("every paint is listed")
    }

    pub fn info(self) -> &'static PaintInfo {
        &PAINTS[self.index()]
    }
}

/// How a paint looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Solid(Rgb),
    /// Horizontal stripes of equal height, from the top of the wall down.
    Stripes(&'static [Rgb]),
}

/// How a listed paint looks; the custom paint's colour is part of the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintLook {
    Fixed(Paint),
    Custom,
}

/// A paint in the list.
#[derive(Debug, PartialEq, Eq)]
pub struct PaintInfo {
    pub id: PaintId,
    /// The name used in saved data.
    pub key: &'static str,
    pub name: &'static str,
    pub look: PaintLook,
}

pub const TRANS_FLAG_STRIPES: [Rgb; 5] = [
    Rgb::hex("#5bcefa"),
    Rgb::hex("#f5a9b8"),
    Rgb::hex("#ffffff"),
    Rgb::hex("#f5a9b8"),
    Rgb::hex("#5bcefa"),
];

/// The custom colour before the player picks one.
pub const DEFAULT_CUSTOM_COLOUR: Rgb = Rgb::hex("#14b8a6");
pub const DEFAULT_PAINT_ID: PaintId = PaintId::TransFlag;

const fn solid(id: PaintId, key: &'static str, name: &'static str, colour: &str) -> PaintInfo {
    PaintInfo {
        id,
        key,
        name,
        look: PaintLook::Fixed(Paint::Solid(Rgb::hex(colour))),
    }
}

/// All paints, in the order of their swatches.
pub const PAINTS: [PaintInfo; 9] = [
    PaintInfo {
        id: PaintId::TransFlag,
        key: "trans-flag",
        name: "Trans pride flag",
        look: PaintLook::Fixed(Paint::Stripes(&TRANS_FLAG_STRIPES)),
    },
    solid(PaintId::Blue, "blue", "Blue", "#0284c7"),
    solid(PaintId::Red, "red", "Red", "#dc2626"),
    solid(PaintId::Orange, "orange", "Orange", "#ea580c"),
    solid(PaintId::Yellow, "yellow", "Yellow", "#facc15"),
    solid(PaintId::Green, "green", "Green", "#16a34a"),
    solid(PaintId::Purple, "purple", "Purple", "#9333ea"),
    solid(PaintId::Pink, "pink", "Pink", "#ec4899"),
    PaintInfo {
        id: PaintId::Custom,
        key: "custom",
        name: "Custom colour",
        look: PaintLook::Custom,
    },
];

/// A wall-local vertical range that a paint applies one colour to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub top: f64,
    pub bottom: f64,
    pub colour: Rgb,
}

impl Paint {
    /// The colour this paint puts on the wall at the wall-local height `wall_y`.
    pub fn colour_at(self, wall_y: f64) -> Rgb {
        match self {
            Self::Solid(colour) => colour,
            Self::Stripes(stripes) => {
                let stripe_height = WALL.height / stripes.len() as f64;
                let last = (stripes.len() - 1) as f64;
                stripes[(wall_y / stripe_height).floor().clamp(0.0, last) as usize]
            }
        }
    }

    /// The wall-local vertical ranges this paint applies its colours to, from the top down.
    pub fn bands(self) -> Vec<Band> {
        match self {
            Self::Solid(colour) => vec![Band {
                top: f64::NEG_INFINITY,
                bottom: f64::INFINITY,
                colour,
            }],
            Self::Stripes(stripes) => {
                let stripe_height = WALL.height / stripes.len() as f64;
                (0..stripes.len())
                    .map(|i| Band {
                        top: i as f64 * stripe_height,
                        bottom: (i + 1) as f64 * stripe_height,
                        colour: stripes[i],
                    })
                    .collect()
            }
        }
    }
}

/// The paint the player has chosen, and their custom colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaintSelection {
    pub id: PaintId,
    pub custom_colour: Rgb,
}

impl Default for PaintSelection {
    fn default() -> Self {
        Self {
            id: DEFAULT_PAINT_ID,
            custom_colour: DEFAULT_CUSTOM_COLOUR,
        }
    }
}

impl PaintSelection {
    /// The selected paint.
    pub fn current(&self) -> Paint {
        self.paint(self.id)
    }

    /// How the paint `id` looks with this selection's custom colour (e.g. for its swatch).
    pub fn paint(&self, id: PaintId) -> Paint {
        match id.info().look {
            PaintLook::Fixed(paint) => paint,
            PaintLook::Custom => Paint::Solid(self.custom_colour),
        }
    }

    pub fn select(&mut self, id: PaintId) {
        self.id = id;
    }

    /// Selects the next (`step` > 0) or previous paint, wrapping around.
    pub fn cycle(&mut self, step: i32) {
        let count = PAINTS.len() as i64;
        let index = (self.id.index() as i64 + i64::from(step)).rem_euclid(count);
        self.select(PAINTS[index as usize].id);
    }

    /// Sets the custom colour and selects the custom paint.
    pub fn set_custom_colour(&mut self, colour: Rgb) {
        self.custom_colour = colour;
        self.select(PaintId::Custom);
    }

    /// The JSON the JavaScript version stores: `{"id":"…","customColor":"#rrggbb"}`.
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":"{}","customColor":"{}"}}"#,
            self.id.as_str(),
            self.custom_colour
        )
    }

    /// Reads saved JSON like the JavaScript version: whatever is missing or invalid keeps its default.
    pub fn from_json(text: &str) -> Self {
        let mut selection = Self::default();
        let Some(saved) = Json::parse(text) else {
            return selection;
        };
        if let Some(colour) = saved.string_member("customColor").and_then(Rgb::parse) {
            selection.custom_colour = colour;
        }
        if let Some(id) = saved.string_member("id").and_then(PaintId::from_key) {
            selection.id = id;
        }
        selection
    }
}

/// The paint whose swatch is at view position (`x`, `y`), if any.
pub fn paint_swatch_at(x: f64, y: f64) -> Option<PaintId> {
    PAINTS
        .iter()
        .enumerate()
        .find(|(i, _)| paint_swatch_hit_rect(*i).contains(x, y))
        .map(|(_, paint)| paint.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: Rgb = TRANS_FLAG_STRIPES[0];
    const PINK: Rgb = TRANS_FLAG_STRIPES[1];
    const WHITE: Rgb = TRANS_FLAG_STRIPES[2];

    /// Centre of the n-th paint swatch in the HUD.
    fn swatch_centre(n: usize) -> (f64, f64) {
        (584.0 + n as f64 * 23.0 + 9.0, 20.0)
    }

    #[test]
    fn the_trans_pride_flag_is_the_default() {
        assert_eq!(PaintSelection::default().id, PaintId::TransFlag);
        assert_eq!(
            PaintSelection::default().custom_colour.to_string(),
            "#14b8a6"
        );
    }

    #[test]
    fn the_flag_has_five_stripes() {
        let flag = PaintSelection::default().current();
        let colours = [0.0, 100.0, 175.0, 250.0, 349.0].map(|y| flag.colour_at(y));
        assert_eq!(colours, [BLUE, PINK, WHITE, PINK, BLUE]);
        assert_eq!(flag.colour_at(-5.0), BLUE, "clamped above the wall");
        assert_eq!(flag.colour_at(400.0), BLUE, "clamped below the wall");
        let bands = flag.bands();
        assert_eq!(bands.len(), 5);
        assert_eq!(
            (bands[2].top, bands[2].bottom, bands[2].colour),
            (140.0, 210.0, WHITE)
        );
    }

    #[test]
    fn a_solid_paint_has_one_endless_band() {
        let red = Paint::Solid(Rgb::hex("#dc2626"));
        assert_eq!(red.colour_at(123.0), Rgb::hex("#dc2626"));
        let bands = red.bands();
        assert_eq!(bands.len(), 1);
        assert!(bands[0].top.is_infinite() && bands[0].bottom.is_infinite());
    }

    #[test]
    fn paints_match_the_javascript_list() {
        let keys = PAINTS.map(|paint| paint.key);
        assert_eq!(
            keys,
            [
                "trans-flag",
                "blue",
                "red",
                "orange",
                "yellow",
                "green",
                "purple",
                "pink",
                "custom"
            ]
        );
        for paint in &PAINTS {
            assert_eq!(PaintId::from_key(paint.key), Some(paint.id));
        }
        assert_eq!(PaintId::from_key("plaid"), None);
    }

    #[test]
    fn swatches_select_paints() {
        let (x, y) = swatch_centre(2);
        assert_eq!(paint_swatch_at(x, y), Some(PaintId::Red));
        let (x, y) = swatch_centre(8);
        assert_eq!(paint_swatch_at(x, y), Some(PaintId::Custom));
        assert_eq!(paint_swatch_at(400.0, 200.0), None);
    }

    #[test]
    fn cycles_through_the_paints() {
        let mut selection = PaintSelection::default();
        selection.cycle(1);
        assert_eq!(selection.id, PaintId::Blue);
        selection.cycle(-1);
        selection.cycle(-1);
        assert_eq!(selection.id, PaintId::Custom, "wraps around");
    }

    #[test]
    fn uses_a_custom_colour() {
        let mut selection = PaintSelection::default();
        selection.set_custom_colour(Rgb::hex("#123456"));
        assert_eq!(selection.id, PaintId::Custom);
        assert_eq!(selection.current(), Paint::Solid(Rgb::hex("#123456")));
    }

    #[test]
    fn saves_the_same_json_as_the_javascript_version() {
        let selection = PaintSelection {
            id: PaintId::Purple,
            custom_colour: Rgb::hex("#abcdef"),
        };
        assert_eq!(
            selection.to_json(),
            r##"{"id":"purple","customColor":"#abcdef"}"##
        );
        assert_eq!(PaintSelection::from_json(&selection.to_json()), selection);
    }

    #[test]
    fn falls_back_to_the_defaults_on_broken_saved_data() {
        for text in [
            "{not json",
            "null",
            "42",
            r#""blue""#,
            "[]",
            r#"{"id":"plaid","customColor":"red"}"#,
        ] {
            assert_eq!(
                PaintSelection::from_json(text),
                PaintSelection::default(),
                "{text}"
            );
        }
        let half_valid = PaintSelection::from_json(r##"{"id":"plaid","customColor":"#ABCDEF"}"##);
        assert_eq!(half_valid.id, PaintId::TransFlag);
        assert_eq!(half_valid.custom_colour, Rgb::hex("#abcdef"));
    }
}
