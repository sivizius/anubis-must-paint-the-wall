//! Gamepad rumble for cat logistics, as in the browser version (#32): short
//! pulses when the cat is picked up and put down, and a soothing purr while
//! Anubis carries or pets it; nothing else rumbles. V switches it off.
//!
//! The motors are set to a strength for a while, not to a frequency, so the
//! purr is imitated with gentle pulses of the weak motor at the rhythm of a
//! cat's breathing. A new pulse replaces the one playing, so pulses are played
//! one after another, frame by frame, from a [`RumbleSchedule`]. Everything
//! here is plain state; `devices.rs` plays the pulses with gilrs.

use game_core::{Event, Game, PlayerState};

/// One effect of both motors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    pub duration_ms: f64,
    /// Strength of the strong (low-frequency) motor, from 0 to 1.
    pub strong: f64,
    /// Strength of the weak (high-frequency) motor, from 0 to 1.
    pub weak: f64,
}

/// A pattern like the phone's vibration: milliseconds on, off, on, …
pub type Pattern = &'static [u32];

/// Anubis picks up the cat: one short, gentle pulse.
pub const PICK_UP_PATTERN: Pattern = &[40];
/// The cat is back in its bed: two soft taps.
pub const PUT_DOWN_PATTERN: Pattern = &[25, 90, 25];

/// The pulses for picking up and putting down the cat: gentle, mostly the weak motor.
const CAT_PULSE_STRONG: f64 = 0.2;
const CAT_PULSE_WEAK: f64 = 0.5;

/// A cat breathes in and out in about two seconds; it purrs on both, a little softer out.
const BREATHING_IN: Pulse = Pulse {
    duration_ms: 900.0,
    strong: 0.0,
    weak: 0.12,
};
const BREATHING_OUT: Pulse = Pulse {
    duration_ms: 900.0,
    strong: 0.0,
    weak: 0.08,
};
/// The short pause after each half of a breath.
const BREATH_PAUSE_MS: f64 = 100.0;
/// The purr starts after the pick-up pulse has ended.
const PURR_DELAY_MS: f64 = 300.0;

/// Which half of a breath comes next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Breath {
    In,
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Purr {
    next_breath: Breath,
    /// When the next half of a breath starts, in milliseconds.
    next_at: f64,
}

/// Which pulses to play when.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RumbleSchedule {
    /// Pulses of a pattern, with the time to play them at (milliseconds), oldest first.
    pending: Vec<(f64, Pulse)>,
    purr: Option<Purr>,
}

impl RumbleSchedule {
    /// Plays a pattern from `now` (milliseconds) as gentle pulses.
    pub fn play_pattern(&mut self, now: f64, pattern: Pattern) {
        let mut at = now;
        for (index, &milliseconds) in pattern.iter().enumerate() {
            let duration_ms = f64::from(milliseconds);
            if index % 2 == 0 {
                let pulse = Pulse {
                    duration_ms,
                    strong: CAT_PULSE_STRONG,
                    weak: CAT_PULSE_WEAK,
                };
                self.pending.push((at, pulse));
            }
            at += duration_ms;
        }
    }

    pub fn is_purring(&self) -> bool {
        self.purr.is_some()
    }

    /// Starts purring shortly after `now`, unless it already purrs.
    pub fn start_purring(&mut self, now: f64) {
        self.purr.get_or_insert(Purr {
            next_breath: Breath::In,
            next_at: now + PURR_DELAY_MS,
        });
    }

    pub fn stop_purring(&mut self) {
        self.purr = None;
    }

    /// Forgets every pulse not played yet, and stops purring.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.stop_purring();
    }

    /// The pulse to play at `now`, if one is due: the latest, as each replaces the one before.
    pub fn take_due(&mut self, now: f64) -> Option<Pulse> {
        let mut due = None;
        if let Some(purr) = &mut self.purr
            && now >= purr.next_at
        {
            let pulse = match purr.next_breath {
                Breath::In => BREATHING_IN,
                Breath::Out => BREATHING_OUT,
            };
            purr.next_breath = match purr.next_breath {
                Breath::In => Breath::Out,
                Breath::Out => Breath::In,
            };
            // From now rather than the planned time, so slow frames cause no bursts.
            purr.next_at = now + pulse.duration_ms + BREATH_PAUSE_MS;
            due = Some(pulse);
        }
        // Pulses of a pattern go over the purr.
        while let Some(&(at, pulse)) = self.pending.first()
            && at <= now
        {
            self.pending.remove(0);
            due = Some(pulse);
        }
        due
    }
}

/// What the motors should do after a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rumble {
    Play(Pulse),
    /// Stop at once (the cat was put down, the game paused or ended, …).
    Stop,
}

/// Whether rumble is on, and what it plays.
#[derive(Clone, Debug)]
pub struct Haptics {
    enabled: bool,
    schedule: RumbleSchedule,
    /// Timestamp of the last frame, in milliseconds; events are timed by it.
    last_frame: f64,
    /// What to tell the motors after this frame, if anything.
    pending: Option<Rumble>,
}

impl Haptics {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            schedule: RumbleSchedule::default(),
            last_frame: 0.0,
            pending: None,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Switches rumble on or off; off stops the motors at once.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.stop();
        }
    }

    /// Reacts to an event of the game: only the cat's pick-up and return to bed are felt.
    pub fn handle_event(&mut self, event: Event) {
        let pattern = match event {
            Event::CatPickedUp => PICK_UP_PATTERN,
            Event::CatInBed => PUT_DOWN_PATTERN,
            _ => return,
        };
        if self.enabled {
            self.schedule.play_pattern(self.last_frame, pattern);
        }
    }

    /// Once per frame at `now` (milliseconds), after the game's steps; `focused` is whether
    /// the window has the focus. Returns what to tell the motors, if anything.
    pub fn frame(&mut self, now: f64, game: &Game, focused: bool) -> Option<Rumble> {
        self.last_frame = now;
        let playing = !game.is_over() && !game.is_paused() && focused;
        let purring = playing && self.enabled && is_cat_held(game);
        if purring {
            self.schedule.start_purring(now);
        } else if self.schedule.is_purring() {
            self.schedule.stop_purring();
            self.pending = Some(Rumble::Stop);
        }
        if let Some(pulse) = self.schedule.take_due(now) {
            self.pending = Some(Rumble::Play(pulse));
        }
        self.pending.take()
    }

    /// Stops the motors at once and forgets the pulses still to come (e.g. when the game is paused).
    pub fn stop(&mut self) {
        self.schedule.clear();
        self.pending = Some(Rumble::Stop);
    }
}

/// Whether Anubis holds the cat: carrying it, or sitting and petting it.
pub fn is_cat_held(game: &Game) -> bool {
    matches!(
        game.player().state,
        PlayerState::CarryingCat | PlayerState::PettingCat
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pulses played every 10 ms from `from` to `to`, with their times.
    fn played(schedule: &mut RumbleSchedule, from: u32, to: u32) -> Vec<(u32, Pulse)> {
        (from..=to)
            .step_by(10)
            .filter_map(|now| Some((now, schedule.take_due(f64::from(now))?)))
            .collect()
    }

    #[test]
    fn patterns_play_their_on_times() {
        let mut schedule = RumbleSchedule::default();
        schedule.play_pattern(0.0, PUT_DOWN_PATTERN);
        let pulses = played(&mut schedule, 0, 1000);
        let times: Vec<_> = pulses.iter().map(|(at, _)| *at).collect();
        assert_eq!(times, [0, 120]);
        assert!(pulses.iter().all(|(_, pulse)| pulse.duration_ms == 25.0));
    }

    #[test]
    fn purrs_with_the_weak_motor_at_breathing_rhythm() {
        let mut schedule = RumbleSchedule::default();
        schedule.play_pattern(0.0, PICK_UP_PATTERN);
        schedule.start_purring(0.0);
        let pulses = played(&mut schedule, 0, 4000);
        let times: Vec<_> = pulses.iter().map(|(at, _)| *at).collect();
        assert_eq!(times, [0, 300, 1300, 2300, 3300]);
        assert!(pulses[1..].iter().all(|(_, pulse)| pulse.strong == 0.0));
        assert!(pulses[1..].iter().all(|(_, pulse)| pulse.weak <= 0.12));
    }

    #[test]
    fn stopping_ends_the_purr_and_clearing_forgets_patterns() {
        let mut schedule = RumbleSchedule::default();
        schedule.start_purring(0.0);
        assert!(schedule.is_purring());
        schedule.stop_purring();
        assert!(!schedule.is_purring());
        assert_eq!(schedule.take_due(1000.0), None);
        schedule.play_pattern(0.0, PICK_UP_PATTERN);
        schedule.clear();
        assert_eq!(schedule.take_due(1000.0), None);
    }

    fn game_with_the_cat_carried() -> Game {
        let mut game = Game::new(1);
        game.player_mut().state = PlayerState::CarryingCat;
        game
    }

    #[test]
    fn picking_up_the_cat_pulses_then_purrs() {
        let game = game_with_the_cat_carried();
        let mut haptics = Haptics::new(true);
        haptics.handle_event(Event::CatPickedUp);
        let Some(Rumble::Play(pulse)) = haptics.frame(0.0, &game, true) else {
            panic!("the pick-up pulse");
        };
        assert_eq!(pulse.duration_ms, 40.0);
        assert_eq!(haptics.frame(100.0, &game, true), None);
        assert!(matches!(
            haptics.frame(400.0, &game, true),
            Some(Rumble::Play(BREATHING_IN))
        ));
    }

    #[test]
    fn the_purr_stops_when_the_cat_is_put_down_or_the_window_left() {
        let mut game = game_with_the_cat_carried();
        let mut haptics = Haptics::new(true);
        haptics.frame(0.0, &game, true);
        assert_eq!(haptics.frame(500.0, &game, false), Some(Rumble::Stop));
        haptics.frame(600.0, &game, true);
        game.player_mut().state = PlayerState::Walking;
        assert_eq!(haptics.frame(700.0, &game, true), Some(Rumble::Stop));
        assert_eq!(haptics.frame(2000.0, &game, true), None);
    }

    #[test]
    fn pausing_stops_the_purr() {
        let mut game = game_with_the_cat_carried();
        let mut haptics = Haptics::new(true);
        haptics.frame(0.0, &game, true);
        game.pause();
        assert_eq!(haptics.frame(100.0, &game, true), Some(Rumble::Stop));
    }

    #[test]
    fn switched_off_nothing_rumbles() {
        let game = game_with_the_cat_carried();
        let mut haptics = Haptics::new(true);
        haptics.frame(0.0, &game, true);
        haptics.set_enabled(false);
        assert!(!haptics.is_enabled());
        assert_eq!(haptics.frame(10.0, &game, true), Some(Rumble::Stop));
        haptics.handle_event(Event::CatInBed);
        for now in [500.0, 1000.0, 2000.0] {
            assert_eq!(haptics.frame(now, &game, true), None);
        }
    }

    #[test]
    fn other_events_are_not_felt() {
        let game = Game::new(1);
        let mut haptics = Haptics::new(true);
        haptics.handle_event(Event::BucketKnockedOver);
        assert_eq!(haptics.frame(0.0, &game, true), None);
        haptics.handle_event(Event::CatInBed);
        assert!(matches!(
            haptics.frame(10.0, &game, true),
            Some(Rumble::Play(_))
        ));
    }
}
