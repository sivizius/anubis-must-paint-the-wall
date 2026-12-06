//! Two secrets for a deep press (Force Touch, a pen pressed hard, or a hard
//! press on a pressure-sensitive screen), found by curious players:
//!
//! - a deep press on the sleeping cat delights it: it stretches, and a heart
//!   pops up; it neither wakes up nor changes anything else;
//! - a deep press on the sun, while it is seen through a window, makes Ra halt
//!   it: the day stands still for a while, once per game, and the end screen
//!   credits him.
//!
//! The browser layer detects the deep press and calls [`Game::deep_press`].

use crate::day::{SkyPosition, sun_position};
use crate::game::Game;
use crate::layout::{GROUND_Y, HORIZON_Y, Rect, WALL, WINDOWS};
use crate::outcome::Event;
use crate::world::{BED_X, CatState};

/// Where a deep press reaches the sleeping cat, in view coordinates: a little
/// larger than the cat, from its tail to the tips of its ears.
pub const SLEEPING_CAT_AREA: Rect = Rect::new(BED_X - 24.0, GROUND_Y - 30.0, 48.0, 30.0);
/// How close to the sun's centre a deep press reaches it (it is drawn 7 units wide).
pub const SUN_PRESS_RADIUS: f64 = 18.0;
/// How long the delighted cat stretches, in seconds.
pub const CAT_DELIGHT_DURATION: f64 = 2.5;

/// The state of the secrets during one game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Secrets {
    /// Seconds the delighted cat still stretches.
    cat_delight_left: f64,
    /// Seconds the sun still stands still.
    sun_halt_left: f64,
    /// Whether Ra halted the sun in this game.
    ras_help: bool,
}

impl Secrets {
    /// Uses up `dt` of the sun's halt; returns whether the sun stood still.
    pub fn hold_sun(&mut self, dt: f64) -> bool {
        if self.sun_halt_left <= 0.0 {
            return false;
        }
        self.sun_halt_left = (self.sun_halt_left - dt).max(0.0);
        true
    }
}

/// Whether the sun at `sun` is seen through a window (above the horizon, inside its frame).
fn is_in_a_window(sun: SkyPosition) -> bool {
    sun.y <= HORIZON_Y
        && WINDOWS.iter().any(|window| {
            let window = Rect::new(
                WALL.x + window.x,
                WALL.y + window.y,
                window.width,
                window.height,
            );
            window.contains(sun.x, sun.y)
        })
}

impl Game {
    /// A deep press at view position (`x`, `y`): returns the secret it revealed, if any.
    /// Nothing happens while the game is paused or over.
    pub fn deep_press(&mut self, x: f64, y: f64) -> Option<Event> {
        if self.paused || self.is_over() {
            return None;
        }
        if self.is_sleeping_cat_at(x, y) {
            return self.delight_cat();
        }
        if self.is_visible_sun_at(x, y) {
            return self.halt_the_sun();
        }
        None
    }

    fn is_sleeping_cat_at(&self, x: f64, y: f64) -> bool {
        self.cat.state == CatState::Sleeping && SLEEPING_CAT_AREA.contains(x, y)
    }

    /// The sun, if it is seen through a window.
    pub fn visible_sun(&self) -> Option<SkyPosition> {
        sun_position(self.day_progress()).filter(|&sun| is_in_a_window(sun))
    }

    fn is_visible_sun_at(&self, x: f64, y: f64) -> bool {
        self.visible_sun()
            .is_some_and(|sun| (x - sun.x).hypot(y - sun.y) <= SUN_PRESS_RADIUS)
    }

    /// The cat stretches, unless it already does.
    fn delight_cat(&mut self) -> Option<Event> {
        if self.secrets.cat_delight_left > 0.0 {
            return None;
        }
        self.secrets.cat_delight_left = CAT_DELIGHT_DURATION;
        Some(Event::CatDelighted)
    }

    /// The sun stands still, once per game.
    fn halt_the_sun(&mut self) -> Option<Event> {
        if self.secrets.ras_help {
            return None;
        }
        self.secrets.ras_help = true;
        self.secrets.sun_halt_left = self.config.sun_halt_duration;
        Some(Event::RaHaltedTheSun)
    }

    /// The delighted cat stretches on; a cat that is no longer asleep stops.
    pub(crate) fn update_delighted_cat(&mut self, dt: f64) {
        let left = &mut self.secrets.cat_delight_left;
        *left = if self.cat.state == CatState::Sleeping {
            (*left - dt).max(0.0)
        } else {
            0.0
        };
    }

    /// How far the delighted cat is in its stretch, from 0 to 1, or `None` if it isn't delighted.
    pub fn cat_delight(&self) -> Option<f64> {
        let left = self.secrets.cat_delight_left;
        (left > 0.0).then(|| 1.0 - left / CAT_DELIGHT_DURATION)
    }

    /// Seconds the sun still stands still (0 when it moves).
    pub fn sun_halt_left(&self) -> f64 {
        self.secrets.sun_halt_left
    }

    /// Whether Ra halted the sun in this game.
    pub fn had_ras_help(&self) -> bool {
        self.secrets.ras_help
    }
}
