//! The scripted demo: Anubis paints the trans pride flag from the ladder,
//! refills his brush, carries the cat back to its bed, moves the ladder and
//! paints one more flag, in late afternoon light.
//!
//! Each step holds some controls, either for a fixed time or until the game
//! reaches a state; the demo advances the game by one step of 1/60 s at a time,
//! so the same demo always plays the same. A step that takes too long ends the
//! demo with an error: the game changed, and the script needs adjusting.

use std::fmt;

use game_core::world::LADDER_HEIGHT;
use game_core::{CatState, Event, Game, Input, PaintId, PlayerState};

/// Length of one step of the game, in seconds (as in the browser).
pub const TIME_STEP: f64 = 1.0 / 60.0;
/// Steps of the game per second.
pub const STEPS_PER_SECOND: u32 = 60;

/// The seed of the game; the cat's sleep is set by the script anyway.
pub const SEED: u64 = 69;
/// The time of day the demo starts at, as a share of the day: late afternoon,
/// as the sun sets in the right window.
pub const START_OF_DEMO: f64 = 0.66;
/// The most steps a step of the script may wait for its state (15 s).
const MAX_STEPS: u32 = 900;

/// The controls a step holds.
const NOTHING: Input = Input {
    left: false,
    right: false,
    up: false,
    down: false,
    action: false,
    pointer: None,
};
const LEFT: Input = Input {
    left: true,
    ..NOTHING
};
const RIGHT: Input = Input {
    right: true,
    ..NOTHING
};
const UP: Input = Input {
    up: true,
    ..NOTHING
};
const DOWN: Input = Input {
    down: true,
    ..NOTHING
};
const ACTION: Input = Input {
    action: true,
    ..NOTHING
};

/// These controls, and the action too.
const fn with_action(input: Input) -> Input {
    Input {
        action: true,
        ..input
    }
}

/// One step of the script.
#[derive(Clone, Copy)]
enum Step {
    /// Holds the controls for this many steps of the game.
    Hold(Input, u32),
    /// Holds the controls until the game is in the described state.
    Until(Input, fn(&Game) -> bool, &'static str),
    /// Changes the game, without taking time.
    Change(fn(&mut Game), &'static str),
}

/// Steps of the game in this many tenths of a second.
const fn steps(seconds_tenths: u32) -> u32 {
    seconds_tenths * STEPS_PER_SECOND / 10
}

fn ladder_centre(game: &Game) -> f64 {
    game.ladder().x + game_core::world::LADDER_WIDTH / 2.0
}

fn climbing(game: &Game) -> bool {
    game.player().state == PlayerState::Climbing
}

/// At the top of the ladder: a whole flag's height painted.
fn at_the_top(game: &Game) -> bool {
    game.player().climb_height >= LADDER_HEIGHT - 5.0
}

/// The script, step by step.
const SCRIPT: &[Step] = &[
    Step::Hold(NOTHING, steps(4)),
    // Paint the bottom stripes.
    Step::Until(
        with_action(RIGHT),
        |game| game.player().x >= 380.0,
        "paint the bottom stripes",
    ),
    Step::Until(
        RIGHT,
        |game| game.player().x >= ladder_centre(game),
        "walk to the ladder",
    ),
    Step::Until(UP, climbing, "step onto the ladder"),
    // A full flag.
    Step::Until(with_action(UP), at_the_top, "paint a flag upwards"),
    // Lean over to the other side…
    Step::Hold(with_action(LEFT), steps(3)),
    // …and paint another one.
    Step::Until(
        with_action(DOWN),
        |game| game.player().climb_height <= 0.0,
        "paint a flag downwards",
    ),
    Step::Until(
        DOWN,
        |game| game.player().state == PlayerState::Walking,
        "step off the ladder",
    ),
    // The cat wakes up.
    Step::Change(|game| game.cat_mut().sleep_timer = 0.3, "wake the cat"),
    // Refill at the bucket.
    Step::Until(LEFT, |game| game.player().x <= 236.0, "walk to the bucket"),
    Step::Hold(NOTHING, steps(5)),
    // Catch the cat…
    Step::Until(
        RIGHT,
        |game| game.cat().state == CatState::Carried,
        "catch the cat",
    ),
    // …and put it back to bed.
    Step::Until(
        RIGHT,
        |game| game.cat().state == CatState::Sleeping,
        "carry the cat to its bed",
    ),
    Step::Change(
        |game| game.cat_mut().sleep_timer = f64::INFINITY,
        "keep the cat asleep",
    ),
    Step::Until(
        LEFT,
        |game| game.player().x <= ladder_centre(game) + 4.0,
        "walk back to the ladder",
    ),
    Step::Hold(NOTHING, steps(1)),
    // Grab the ladder…
    Step::Hold(ACTION, steps(1)),
    // …and move it.
    Step::Until(
        with_action(RIGHT),
        |game| game.ladder().x >= 615.0,
        "move the ladder",
    ),
    Step::Hold(NOTHING, steps(2)),
    Step::Until(
        RIGHT,
        |game| game.player().x >= ladder_centre(game),
        "walk to the moved ladder",
    ),
    Step::Until(UP, climbing, "step onto the moved ladder"),
    // One more flag.
    Step::Until(with_action(UP), at_the_top, "paint one more flag"),
    Step::Hold(NOTHING, steps(12)),
];

/// A step of the script that did not reach its state in time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedOut {
    /// What the step was meant to do.
    pub step: &'static str,
    /// When it started, in steps of the game since the start of the demo.
    pub started_at: u32,
}

impl fmt::Display for TimedOut {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the demo's step \"{}\" (from {:.1} s) timed out after {} s",
            self.step,
            f64::from(self.started_at) / f64::from(STEPS_PER_SECOND),
            MAX_STEPS / STEPS_PER_SECOND,
        )
    }
}

impl std::error::Error for TimedOut {}

/// The demo, playing on its own [`Game`].
pub struct Demo {
    game: Game,
    /// The next step of the script.
    next: usize,
    /// Steps of the game taken in the current step of the script.
    in_step: u32,
    /// Steps of the game since the start.
    steps: u32,
    /// The controls held in the last step of the game.
    held: Input,
    /// The events of the whole demo so far.
    events: Vec<Event>,
}

impl Default for Demo {
    fn default() -> Self {
        Self::new()
    }
}

impl Demo {
    /// The game set up for the demo: the trans pride flag, late afternoon, and
    /// the cat asleep until the script wakes it.
    pub fn new() -> Self {
        let mut game = Game::new(SEED);
        game.select_paint(PaintId::TransFlag);
        game.set_elapsed(START_OF_DEMO * game.config().day_length);
        game.cat_mut().sleep_timer = f64::INFINITY;
        Self {
            game,
            next: 0,
            in_step: 0,
            steps: 0,
            held: NOTHING,
            events: Vec::new(),
        }
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    /// The game, for drawing (which takes the paint layer's changes).
    pub fn game_mut(&mut self) -> &mut Game {
        &mut self.game
    }

    /// Steps of the game played so far.
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// The input of the last step of the game.
    pub fn input(&self) -> Input {
        self.held
    }

    /// Every event of the demo so far, oldest first.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Advances the demo by one step of the game; `Ok(false)` once it has ended.
    pub fn advance(&mut self) -> Result<bool, TimedOut> {
        let Some(held) = self.next_held()? else {
            return Ok(false);
        };
        self.held = held;
        let events = self.game.update(TIME_STEP, &held);
        self.events.extend_from_slice(events);
        self.in_step += 1;
        self.steps += 1;
        Ok(true)
    }

    /// Plays the demo to its end, without drawing.
    pub fn play_to_the_end(&mut self) -> Result<(), TimedOut> {
        while self.advance()? {}
        Ok(())
    }

    /// The controls of the next step of the game, or `None` at the end of the script.
    fn next_held(&mut self) -> Result<Option<Input>, TimedOut> {
        while let Some(&step) = SCRIPT.get(self.next) {
            match step {
                Step::Hold(held, steps) if self.in_step < steps => return Ok(Some(held)),
                Step::Until(held, done, _) if !done(&self.game) => {
                    if self.in_step >= MAX_STEPS {
                        return Err(self.timed_out(step));
                    }
                    return Ok(Some(held));
                }
                Step::Change(change, _) => change(&mut self.game),
                Step::Hold(..) | Step::Until(..) => {}
            }
            self.next += 1;
            self.in_step = 0;
        }
        Ok(None)
    }

    fn timed_out(&self, step: Step) -> TimedOut {
        let name = match step {
            Step::Until(_, _, name) | Step::Change(_, name) => name,
            Step::Hold(..) => "hold",
        };
        TimedOut {
            step: name,
            started_at: self.steps - self.in_step,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_to_its_end() {
        let mut demo = Demo::new();
        demo.play_to_the_end().expect("the demo plays to its end");
        let seconds = f64::from(demo.steps()) / f64::from(STEPS_PER_SECOND);
        assert!(
            (10.0..20.0).contains(&seconds),
            "the demo took {seconds:.1} s"
        );
        // Over, and it stays over.
        assert_eq!(demo.advance(), Ok(false));
        assert_eq!(demo.input(), Input::default());
    }

    #[test]
    fn ends_on_the_moved_ladder_with_the_cat_in_bed() {
        let mut demo = Demo::new();
        demo.play_to_the_end().expect("the demo plays to its end");
        let game = demo.game();
        assert!(!game.is_over(), "the day must not end during the demo");
        assert_eq!(game.player().state, PlayerState::Climbing);
        assert!(at_the_top(game));
        assert!(game.ladder().x >= 615.0);
        assert_eq!(game.cat().state, CatState::Sleeping);
        assert!(!game.bucket().knocked_over);
        // Three flags' worth of paint on the wall.
        assert!(game.painted_percent() > 10, "{} %", game.painted_percent());
    }

    #[test]
    fn the_cat_wakes_and_goes_back_to_bed() {
        let mut demo = Demo::new();
        demo.play_to_the_end().expect("the demo plays to its end");
        let events = demo.events();
        let position = |wanted: Event| events.iter().position(|&event| event == wanted);
        let woke = position(Event::CatWokeUp).expect("the cat wakes up");
        let picked_up = position(Event::CatPickedUp).expect("Anubis picks the cat up");
        let in_bed = position(Event::CatInBed).expect("the cat goes back to bed");
        assert!(woke < picked_up && picked_up < in_bed);
        assert_eq!(
            events
                .iter()
                .filter(|&&event| event == Event::CatWokeUp)
                .count(),
            1,
            "the cat sleeps for the rest of the demo"
        );
        let grabbed = position(Event::LadderGrabbed).expect("Anubis moves the ladder");
        assert!(in_bed < grabbed);
    }

    #[test]
    fn starts_in_late_afternoon() {
        let demo = Demo::new();
        let game = demo.game();
        assert_eq!(game.day_progress(), START_OF_DEMO);
        assert_eq!(game.paint_selection().id, PaintId::TransFlag);
        assert_eq!(demo.steps(), 0);
    }

    #[test]
    fn reports_steps_that_time_out() {
        let mut demo = Demo::new();
        // Anubis can't walk: the first stripes take for ever.
        demo.game_mut().config_mut().player_speed = 0.0;
        let error = demo.play_to_the_end().expect_err("the demo cannot go on");
        assert_eq!(error.step, "paint the bottom stripes");
        assert_eq!(error.started_at, steps(4));
        assert_eq!(
            error.to_string(),
            "the demo's step \"paint the bottom stripes\" (from 0.4 s) timed out after 15 s"
        );
    }
}
