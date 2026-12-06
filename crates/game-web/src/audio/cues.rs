//! When to play which sound effect: from the core's events, and from what
//! Anubis does between them (his steps, the rungs he climbs).

use core::f64::consts::PI;

use game_core::{Event, Outcome, Player, PlayerState};

/// A sound effect to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// The cat woke up.
    Meow,
    Footstep,
    /// Grabbing the ladder, or the ladder rattling while carried.
    LadderKnock,
    LadderSetDown,
    /// A rung under Anubis' feet.
    LadderCreak,
    BucketKnockedOver,
    Victory,
    Defeat,
}

/// A foot touches the ground every half cycle of the walking animation
/// (the legs swing with the sine of the walk cycle).
const WALK_CYCLE_PER_STEP: f64 = PI;
/// While the ladder is carried, it rattles on every other step.
const STEPS_PER_LADDER_RATTLE: i64 = 2;
/// Distance between the ladder's rungs (as drawn by `game-render`).
const RUNG_SPACING: f64 = 24.0;

/// Remembers Anubis' walk and climb between steps, to find each footstep and rung.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CueTracker {
    /// Steps taken in the current walk (whole half cycles of the walk cycle).
    steps: i64,
    /// The rung below Anubis' feet, while climbing.
    rung: Option<i64>,
}

impl CueTracker {
    /// The cues of one step of the game, given its events and Anubis afterwards.
    pub fn cues(&mut self, events: &[Event], player: &Player) -> Vec<Cue> {
        let mut cues: Vec<Cue> = events
            .iter()
            .filter_map(|&event| event_cue(event))
            .collect();
        cues.extend(self.footstep(player));
        cues.extend(self.rung(player));
        cues
    }

    fn footstep(&mut self, player: &Player) -> Vec<Cue> {
        let steps = (player.walk_cycle / WALK_CYCLE_PER_STEP).floor() as i64;
        let previous = std::mem::replace(&mut self.steps, steps);
        if player.walk_cycle <= 0.0 || steps <= previous {
            return Vec::new();
        }
        let rattles =
            player.state == PlayerState::MovingLadder && steps % STEPS_PER_LADDER_RATTLE == 0;
        if rattles {
            vec![Cue::Footstep, Cue::LadderKnock]
        } else {
            vec![Cue::Footstep]
        }
    }

    fn rung(&mut self, player: &Player) -> Option<Cue> {
        if player.state != PlayerState::Climbing {
            self.rung = None;
            return None;
        }
        let rung = (player.climb_height / RUNG_SPACING).floor() as i64;
        let previous = self.rung.replace(rung);
        (previous.is_some_and(|previous| previous != rung)).then_some(Cue::LadderCreak)
    }
}

/// The sound of an event, if it has one. Petting and picking up the cat are
/// heard as its purring (see [`purr_level`]); painting makes no sound.
fn event_cue(event: Event) -> Option<Cue> {
    match event {
        Event::CatWokeUp => Some(Cue::Meow),
        // The easter egg: a happy chirp from the delighted cat.
        Event::CatDelighted => Some(Cue::Meow),
        Event::LadderGrabbed => Some(Cue::LadderKnock),
        Event::LadderReleased => Some(Cue::LadderSetDown),
        Event::ClimbingStarted => Some(Cue::LadderCreak),
        Event::ClimbingStopped => Some(Cue::Footstep),
        Event::BucketKnockedOver => Some(Cue::BucketKnockedOver),
        Event::GameOver(Outcome::Won) => Some(Cue::Victory),
        Event::GameOver(Outcome::Bucket | Outcome::Night) => Some(Cue::Defeat),
        // Ra halting the sun is seen, not heard: the sun glows.
        Event::CatPickedUp
        | Event::CatInBed
        | Event::PettingStarted
        | Event::PettingStopped
        | Event::RaHaltedTheSun => None,
    }
}

/// How loud the cat purrs: while carried, and louder while petted; silent otherwise.
pub fn purr_level(player: &Player, game_over: bool) -> f64 {
    match player.state {
        _ if game_over => 0.0,
        PlayerState::CarryingCat => 0.6,
        PlayerState::PettingCat => 1.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walking(walk_cycle: f64) -> Player {
        Player {
            walk_cycle,
            ..Player::new()
        }
    }

    #[test]
    fn a_footstep_on_every_half_walk_cycle() {
        let mut tracker = CueTracker::default();
        let mut footsteps = 0;
        let mut walk_cycle = 0.0;
        // Two seconds of walking at 13 radians per second: 26 / π steps.
        for _ in 0..120 {
            walk_cycle += 13.0 / 60.0;
            footsteps += tracker
                .cues(&[], &walking(walk_cycle))
                .iter()
                .filter(|&&cue| cue == Cue::Footstep)
                .count();
        }
        assert_eq!(footsteps, (26.0 / PI).floor() as usize);
    }

    #[test]
    fn standing_still_makes_no_footsteps() {
        let mut tracker = CueTracker::default();
        assert!(tracker.cues(&[], &walking(4.0)).contains(&Cue::Footstep));
        assert!(tracker.cues(&[], &walking(0.0)).is_empty(), "he stopped");
        assert!(tracker.cues(&[], &walking(0.0)).is_empty());
        assert!(
            tracker.cues(&[], &walking(0.2)).is_empty(),
            "the foot is lifted"
        );
        assert!(tracker.cues(&[], &walking(3.2)).contains(&Cue::Footstep));
    }

    #[test]
    fn the_carried_ladder_rattles_on_every_other_step() {
        let mut tracker = CueTracker::default();
        let carrying = |walk_cycle| Player {
            state: PlayerState::MovingLadder,
            ..walking(walk_cycle)
        };
        let knocks = (1..=6)
            .filter(|&step| {
                tracker
                    .cues(&[], &carrying(f64::from(step) * PI + 0.1))
                    .contains(&Cue::LadderKnock)
            })
            .count();
        assert_eq!(knocks, 3);
    }

    #[test]
    fn a_creak_for_every_rung_climbed() {
        let mut tracker = CueTracker::default();
        let mut creaks = 0;
        let mut climber = Player {
            state: PlayerState::Climbing,
            ..Player::new()
        };
        for height in 0..=100 {
            climber.climb_height = f64::from(height);
            creaks += tracker.cues(&[], &climber).len();
        }
        assert_eq!(creaks, 100 / 24);
        for height in (50..=100).rev() {
            climber.climb_height = f64::from(height);
            creaks += tracker.cues(&[], &climber).len();
        }
        assert_eq!(creaks, 100 / 24 + 2, "climbing down past 96 and 72");
    }

    #[test]
    fn events_and_their_sounds() {
        let mut tracker = CueTracker::default();
        let player = Player::new();
        let cues = tracker.cues(
            &[
                Event::CatWokeUp,
                Event::LadderGrabbed,
                Event::LadderReleased,
                Event::PettingStarted,
                Event::GameOver(Outcome::Night),
            ],
            &player,
        );
        assert_eq!(
            cues,
            [Cue::Meow, Cue::LadderKnock, Cue::LadderSetDown, Cue::Defeat]
        );
        assert_eq!(
            tracker.cues(&[Event::GameOver(Outcome::Won)], &player),
            [Cue::Victory]
        );
    }

    #[test]
    fn the_cat_purrs_while_carried_and_more_while_petted() {
        let mut player = Player::new();
        assert_eq!(purr_level(&player, false), 0.0);
        player.state = PlayerState::CarryingCat;
        let carried = purr_level(&player, false);
        player.state = PlayerState::PettingCat;
        assert!(purr_level(&player, false) > carried && carried > 0.0);
        assert_eq!(purr_level(&player, true), 0.0, "not after the end");
    }
}
