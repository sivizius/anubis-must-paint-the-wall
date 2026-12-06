//! Plays the game through its public interface, like the JavaScript tests in
//! `test/*.test.mjs` play game.js: step by step at 60 frames per second.

mod day;
mod game;
mod paint;
mod pause;
mod pet;
mod secrets;
mod share;

use game_core::{Event, Game, Input};

/// One frame at 60 fps.
const FRAME: f64 = 1.0 / 60.0;

/// The number of frames in `seconds`.
fn seconds(seconds: f64) -> usize {
    (seconds * 60.0).round() as usize
}

/// A game with the input held down and the events seen so far.
struct Play {
    game: Game,
    input: Input,
    events: Vec<Event>,
}

impl Play {
    fn new() -> Self {
        Self {
            game: Game::new(1),
            input: Input::default(),
            events: Vec::new(),
        }
    }

    /// For tests that run long enough for the cat to wake up and interfere.
    fn with_cat_asleep() -> Self {
        let mut play = Self::new();
        play.keep_cat_asleep();
        play
    }

    fn keep_cat_asleep(&mut self) {
        self.game.cat_mut().sleep_timer = f64::INFINITY;
    }

    /// Advances by the given number of frames.
    fn step(&mut self, frames: usize) {
        for _ in 0..frames {
            let events = self.game.update(FRAME, &self.input);
            self.events.extend_from_slice(events);
        }
    }

    fn step_seconds(&mut self, duration: f64) {
        self.step(seconds(duration));
    }

    /// Paints for one frame, then lets go.
    fn paint_one_frame(&mut self) {
        self.input.action = true;
        self.step(1);
        self.input.action = false;
    }

    /// Puts Anubis at the ladder's centre.
    fn go_to_ladder(&mut self) {
        let centre = self.game.ladder().centre();
        self.game.player_mut().x = centre;
    }

    /// Takes the events seen so far.
    fn take_events(&mut self) -> Vec<Event> {
        core::mem::take(&mut self.events)
    }
}

/// Whether two numbers are equal up to floating point noise.
fn nearly_equal(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
