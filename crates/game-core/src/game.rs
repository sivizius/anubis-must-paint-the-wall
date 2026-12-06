//! The game: all its state, and read-only access for drawing.
//!
//! The rules (`update` and everything it calls) are in `update.rs`.

use crate::colour::Rgb;
use crate::config::Config;
use crate::layout::{RETRY_BUTTON, SHARE_BUTTON};
use crate::outcome::{EndScreen, Event, Outcome};
use crate::paint::{Paint, PaintId, PaintSelection, paint_swatch_at};
use crate::paint_layer::PaintLayer;
use crate::rng::Rng;
use crate::secrets::Secrets;
use crate::share::DayResult;
use crate::world::{Bucket, Cat, Ladder, Player};

/// The whole game.
#[derive(Clone, Debug)]
pub struct Game {
    pub(crate) config: Config,
    pub(crate) rng: Rng,
    pub(crate) player: Player,
    pub(crate) ladder: Ladder,
    pub(crate) cat: Cat,
    pub(crate) bucket: Bucket,
    pub(crate) paint_layer: PaintLayer,
    pub(crate) paint_selection: PaintSelection,
    /// Seconds of the day that have passed.
    pub(crate) elapsed: f64,
    pub(crate) painted_percent: u32,
    pub(crate) outcome: Option<Outcome>,
    /// Time for animations that keep running whatever the game does.
    pub(crate) scene_time: f64,
    /// Whether action was held in the previous step.
    pub(crate) was_acting: bool,
    /// What happened in the last step.
    pub(crate) events: Vec<Event>,
    /// Whether the game is paused: nothing moves, not even the scene clock.
    pub(crate) paused: bool,
    /// The secrets of a deep press (see `secrets.rs`).
    pub(crate) secrets: Secrets,
}

impl Game {
    /// A new game; `seed` decides how long the cat sleeps.
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            config: Config::DEFAULT,
            rng: Rng::new(seed),
            player: Player::new(),
            ladder: Ladder::new(),
            cat: Cat::asleep(0.0),
            bucket: Bucket::default(),
            paint_layer: PaintLayer::new(),
            paint_selection: PaintSelection::default(),
            elapsed: 0.0,
            painted_percent: 0,
            outcome: None,
            scene_time: 0.0,
            was_acting: false,
            events: Vec::new(),
            paused: false,
            secrets: Secrets::default(),
        };
        game.reset();
        game
    }

    /// Starts a new day. The paint selection, the configuration and the scene clock stay.
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.painted_percent = 0;
        self.outcome = None;
        self.bucket = Bucket::default();
        self.ladder = Ladder::new();
        self.cat = Cat::asleep(self.random_sleep_duration());
        self.player = Player::new();
        self.was_acting = false;
        self.paint_layer.clear();
        self.events.clear();
        self.paused = false;
        self.secrets = Secrets::default();
    }

    pub(crate) fn random_sleep_duration(&mut self) -> f64 {
        self.rng
            .range(self.config.cat_sleep_min, self.config.cat_sleep_max)
    }

    // ---- Pausing ------------------------------------------------------------

    /// Pauses the game; only while it goes on, as the end screen already stops it.
    /// While paused, no time passes (not even for the animations) and no input acts.
    pub fn pause(&mut self) {
        if !self.is_over() {
            self.paused = true;
        }
    }

    pub fn resume(&mut self) {
        self.paused = false;
    }

    /// Pauses a running game, or resumes a paused one.
    pub fn toggle_pause(&mut self) {
        if self.paused {
            self.resume();
        } else {
            self.pause();
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    // ---- Paint selection ----------------------------------------------------

    pub fn select_paint(&mut self, id: PaintId) {
        self.paint_selection.select(id);
    }

    /// Selects the next (`step` > 0) or previous paint, wrapping around.
    pub fn cycle_paint(&mut self, step: i32) {
        self.paint_selection.cycle(step);
    }

    /// Sets the custom colour and selects it.
    pub fn set_custom_colour(&mut self, colour: Rgb) {
        self.paint_selection.set_custom_colour(colour);
    }

    /// Replaces the whole selection, e.g. with one restored from storage.
    pub fn set_paint_selection(&mut self, selection: PaintSelection) {
        self.paint_selection = selection;
    }

    pub fn paint_selection(&self) -> &PaintSelection {
        &self.paint_selection
    }

    /// The selected paint.
    pub fn current_paint(&self) -> Paint {
        self.paint_selection.current()
    }

    // ---- Hit tests ----------------------------------------------------------

    /// Whether a click at view position (`x`, `y`) hits the end screen's button.
    pub fn is_retry_button_at(&self, x: f64, y: f64) -> bool {
        self.is_over() && RETRY_BUTTON.contains(x, y)
    }

    /// Whether a click at view position (`x`, `y`) hits the end screen's "Share" button.
    pub fn is_share_button_at(&self, x: f64, y: f64) -> bool {
        self.is_over() && SHARE_BUTTON.contains(x, y)
    }

    /// The paint whose swatch is at view position (`x`, `y`), if any.
    pub fn paint_swatch_at(&self, x: f64, y: f64) -> Option<PaintId> {
        paint_swatch_at(x, y)
    }

    // ---- State for drawing ----------------------------------------------------

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn ladder(&self) -> &Ladder {
        &self.ladder
    }

    pub fn cat(&self) -> &Cat {
        &self.cat
    }

    pub fn bucket(&self) -> &Bucket {
        &self.bucket
    }

    pub fn paint_layer(&self) -> &PaintLayer {
        &self.paint_layer
    }

    /// Whether the paint layer changed since the last call, so it only has to be uploaded then.
    pub fn take_paint_layer_dirty(&mut self) -> bool {
        self.paint_layer.take_dirty()
    }

    /// How much of the wall is painted, in percent (may exceed 100 a little).
    pub fn painted_percent(&self) -> u32 {
        self.painted_percent
    }

    /// Seconds of the day that have passed.
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }

    /// The day, as a fraction from 0 (before sunrise) to 1 (deep night, game over).
    pub fn day_progress(&self) -> f64 {
        (self.elapsed / self.config.day_length).clamp(0.0, 1.0)
    }

    /// Seconds for animations that run all the time, even after the game is over.
    pub fn scene_time(&self) -> f64 {
        self.scene_time
    }

    /// Why the game ended, if it did.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    /// What the end screen says, once the game is over.
    pub fn end_screen(&self) -> Option<EndScreen> {
        let outcome = self.outcome?;
        let screen = EndScreen::new(
            outcome,
            self.elapsed,
            self.day_progress(),
            self.painted_percent,
        );
        Some(if self.had_ras_help() {
            screen.with_ras_help()
        } else {
            screen
        })
    }

    /// How the day went, once the game is over: for sharing the result.
    pub fn day_result(&self) -> Option<DayResult> {
        Some(DayResult {
            outcome: self.outcome?,
            paint: self.paint_selection.id,
            elapsed: self.elapsed,
            day_progress: self.day_progress(),
            painted_percent: self.painted_percent,
            ras_help: self.had_ras_help(),
        })
    }

    /// The events of the last step.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    // ---- Changing the state, for tests and debug tools --------------------------

    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    pub fn player_mut(&mut self) -> &mut Player {
        &mut self.player
    }

    pub fn ladder_mut(&mut self) -> &mut Ladder {
        &mut self.ladder
    }

    pub fn cat_mut(&mut self) -> &mut Cat {
        &mut self.cat
    }

    pub fn set_elapsed(&mut self, seconds: f64) {
        self.elapsed = seconds;
    }
}
