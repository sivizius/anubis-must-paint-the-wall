//! Which recording or tune a cue plays, how loud and how fast: the same cue
//! isn't repeated too quickly, the same recording isn't picked twice in a row,
//! and the pitch varies a little from one play to the next. The players only
//! carry it out.

use crate::arrangement::{MusicEvent, Scores};
use crate::cues::Cue;
use crate::jingles::{losing_phrase, victory_fanfare};
use crate::samples::{CREAKS, FOOTSTEPS, KNOCKS, MEOWS, Sample};
use crate::score::Piece;

/// Volumes of the recordings, within the effects bus.
pub const MEOW_VOLUME: f32 = 0.7;
pub const FOOTSTEP_VOLUME: f32 = 0.4;
pub const LADDER_KNOCK_VOLUME: f32 = 0.35;
pub const LADDER_SET_DOWN_VOLUME: f32 = 0.55;
pub const LADDER_CREAK_VOLUME: f32 = 0.25;
pub const BUCKET_VOLUME: f32 = 0.7;
/// Volume of the tunes at the end of the day, within the effects bus.
pub const JINGLE_VOLUME: f32 = 0.8;

/// The footsteps are very short clicks of wood: a copy an octave and a half lower,
/// through a low-pass filter, gives them the body of a foot on the floor.
pub const FOOTSTEP_BODY_RATE: f32 = 0.35;
pub const FOOTSTEP_BODY_CUTOFF: f32 = 420.0;
pub const FOOTSTEP_BODY_Q: f32 = 1.0;
pub const FOOTSTEP_BODY_VOLUME: f32 = 1.2;
/// The click itself is softened a little, too.
pub const FOOTSTEP_CUTOFF: f32 = 2800.0;
pub const FOOTSTEP_Q: f32 = 0.7;
/// Pitch varies a little from step to step, so that they don't sound mechanical.
const PITCH_VARIATION: f64 = 0.08;
/// The bucket falling over: the plank sound, lower and slower.
const BUCKET_RATE: f32 = 0.7;
/// The victory fanfare starts a moment after the wall is finished.
const VICTORY_DELAY: f64 = 0.1;
/// The losing phrase starts after the bucket's crash, or as night falls.
const DEFEAT_DELAY: f64 = 0.4;

/// How a cue is played.
#[derive(Clone, Debug, PartialEq)]
pub enum Playback {
    /// A recording at `volume` and playback `rate` (1 is as recorded).
    Sample {
        sample: Sample,
        volume: f32,
        rate: f32,
    },
    /// A footstep at playback `rate`, at [`FOOTSTEP_VOLUME`]: the softened click
    /// and its low body (see the constants above).
    Footstep { sample: Sample, rate: f32 },
    /// A tune, at [`JINGLE_VOLUME`].
    Jingle(Vec<MusicEvent>),
}

/// What a cue plays, and what it is called in the debug log.
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    pub name: &'static str,
    pub playback: Playback,
}

/// The same cue is not repeated within this many seconds, so that effects don't pile up.
fn shortest_repeat(cue: Cue) -> f64 {
    match cue {
        Cue::Footstep => 0.1,
        Cue::LadderKnock | Cue::LadderCreak => 0.12,
        Cue::Meow | Cue::LadderSetDown => 0.3,
        Cue::BucketKnockedOver | Cue::Victory | Cue::Defeat => 1.0,
    }
}

const CUE_COUNT: usize = 8;

fn cue_index(cue: Cue) -> usize {
    match cue {
        Cue::Meow => 0,
        Cue::Footstep => 1,
        Cue::LadderKnock => 2,
        Cue::LadderSetDown => 3,
        Cue::LadderCreak => 4,
        Cue::BucketKnockedOver => 5,
        Cue::Victory => 6,
        Cue::Defeat => 7,
    }
}

/// Decides what the cues play, remembering what played last.
#[derive(Clone, Debug, Default)]
pub struct EffectChooser {
    /// When each cue was last played, on the audio clock.
    last_played: [Option<f64>; CUE_COUNT],
    /// The recording picked last for each cue, so that it is not picked twice in a row.
    last_sample: [Option<Sample>; CUE_COUNT],
}

impl EffectChooser {
    /// What `cue` plays at `now` (on the audio clock), or `None` if it played just
    /// before. `random` gives numbers from 0 to 1; `scores` are the melodies loaded so
    /// far (the tunes need theirs). Call [`EffectChooser::played`] once it did play.
    pub fn choose(
        &mut self,
        cue: Cue,
        now: f64,
        scores: &Scores,
        random: &mut impl FnMut() -> f64,
    ) -> Option<Effect> {
        let index = cue_index(cue);
        if self.last_played[index].is_some_and(|last| now - last < shortest_repeat(cue)) {
            return None;
        }
        let mut one_of = |choices: &[Sample], volume: f32| {
            let sample = self.pick(cue, choices, random);
            recording(sample, volume, varied_pitch(random))
        };
        Some(match cue {
            Cue::Meow => one_of(&MEOWS, MEOW_VOLUME),
            Cue::LadderKnock => one_of(&KNOCKS, LADDER_KNOCK_VOLUME),
            Cue::LadderCreak => one_of(&CREAKS, LADDER_CREAK_VOLUME),
            Cue::Footstep => {
                let sample = self.pick(cue, &FOOTSTEPS, random);
                Effect {
                    name: sample.name(),
                    playback: Playback::Footstep {
                        sample,
                        rate: varied_pitch(random),
                    },
                }
            }
            Cue::LadderSetDown => recording(
                Sample::LadderSetDown,
                LADDER_SET_DOWN_VOLUME,
                varied_pitch(random),
            ),
            Cue::BucketKnockedOver => Effect {
                name: "bucket",
                ..recording(
                    Sample::LadderSetDown,
                    BUCKET_VOLUME,
                    BUCKET_RATE * varied_pitch(random),
                )
            },
            Cue::Victory => {
                let march = scores[Piece::AidaTriumphalMarch.index()].as_ref()?;
                Effect {
                    name: "victory-fanfare",
                    playback: Playback::Jingle(victory_fanfare(march, now + VICTORY_DELAY)),
                }
            }
            Cue::Defeat => {
                let song = scores[Piece::AshikRaAMubtelee.index()].as_ref()?;
                Effect {
                    name: "losing-phrase",
                    playback: Playback::Jingle(losing_phrase(song, now + DEFEAT_DELAY)),
                }
            }
        })
    }

    /// Remembers that `cue` played at `now`.
    pub fn played(&mut self, cue: Cue, now: f64) {
        self.last_played[cue_index(cue)] = Some(now);
    }

    /// Picks a recording of `choices` at random, but not the one picked last time.
    fn pick(&mut self, cue: Cue, choices: &[Sample], random: &mut impl FnMut() -> f64) -> Sample {
        let last = self.last_sample[cue_index(cue)];
        let candidates: Vec<_> = choices
            .iter()
            .filter(|&&sample| Some(sample) != last)
            .collect();
        let index = (random() * candidates.len() as f64) as usize;
        let sample = **candidates.get(index).unwrap_or(&&choices[0]);
        self.last_sample[cue_index(cue)] = Some(sample);
        sample
    }
}

fn recording(sample: Sample, volume: f32, rate: f32) -> Effect {
    Effect {
        name: sample.name(),
        playback: Playback::Sample {
            sample,
            volume,
            rate,
        },
    }
}

/// A playback rate around 1, varied by up to half of [`PITCH_VARIATION`] either way.
fn varied_pitch(random: &mut impl FnMut() -> f64) -> f32 {
    (1.0 + (random() - 0.5) * PITCH_VARIATION) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::tests::score;

    fn scores() -> Scores {
        let tune = score(72.0, 0.0, &[(Some("A4"), 2.0), (Some("E4"), 2.0)]);
        let mut scores = Scores::default();
        scores[Piece::AshikRaAMubtelee.index()] = Some(tune.clone());
        scores[Piece::AidaTriumphalMarch.index()] = Some(tune);
        scores
    }

    fn sample_of(effect: Option<Effect>) -> Sample {
        match effect.map(|effect| effect.playback) {
            Some(Playback::Sample { sample, .. } | Playback::Footstep { sample, .. }) => sample,
            other => panic!("not a recording: {other:?}"),
        }
    }

    fn rate_of(effect: Option<Effect>) -> f32 {
        match effect.map(|effect| effect.playback) {
            Some(Playback::Sample { rate, .. } | Playback::Footstep { rate, .. }) => rate,
            other => panic!("not a recording: {other:?}"),
        }
    }

    fn jingle_of(effect: Option<Effect>) -> Vec<MusicEvent> {
        match effect.map(|effect| effect.playback) {
            Some(Playback::Jingle(events)) => events,
            other => panic!("not a tune: {other:?}"),
        }
    }

    #[test]
    fn a_cue_is_not_repeated_too_quickly() {
        let mut chooser = EffectChooser::default();
        let mut random = || 0.5;
        let scores = scores();
        assert!(
            chooser
                .choose(Cue::Meow, 1.0, &scores, &mut random)
                .is_some()
        );
        chooser.played(Cue::Meow, 1.0);
        assert!(
            chooser
                .choose(Cue::Meow, 1.2, &scores, &mut random)
                .is_none()
        );
        assert!(
            chooser
                .choose(Cue::Footstep, 1.2, &scores, &mut random)
                .is_some(),
            "another cue"
        );
        assert!(
            chooser
                .choose(Cue::Meow, 1.3, &scores, &mut random)
                .is_some()
        );
    }

    #[test]
    fn the_same_recording_is_not_picked_twice_in_a_row() {
        let mut chooser = EffectChooser::default();
        let scores = scores();
        let mut previous = None;
        for step in 0..20 {
            let time = f64::from(step);
            let sample = sample_of(chooser.choose(Cue::Footstep, time, &scores, &mut || 0.0));
            assert!(FOOTSTEPS.contains(&sample));
            assert_ne!(Some(sample), previous);
            previous = Some(sample);
        }
        let mut last = || 0.999;
        assert_eq!(
            sample_of(chooser.choose(Cue::LadderKnock, 0.0, &scores, &mut last)),
            Sample::LadderKnock2
        );
        assert_eq!(
            sample_of(chooser.choose(Cue::LadderKnock, 1.0, &scores, &mut last)),
            Sample::LadderKnock1
        );
    }

    #[test]
    fn the_pitch_varies_a_little() {
        let mut chooser = EffectChooser::default();
        let scores = scores();
        let low = rate_of(chooser.choose(Cue::LadderCreak, 0.0, &scores, &mut || 0.0));
        let high = rate_of(chooser.choose(Cue::LadderCreak, 1.0, &scores, &mut || 1.0));
        assert!((low - 0.96).abs() < 1e-6 && (high - 1.04).abs() < 1e-6);
        let bucket = rate_of(chooser.choose(Cue::BucketKnockedOver, 0.0, &scores, &mut || 0.5));
        assert!((bucket - BUCKET_RATE).abs() < 1e-6);
    }

    #[test]
    fn every_cue_plays_something_with_a_name() {
        let scores = scores();
        let cues = [
            (Cue::Meow, "meow-"),
            (Cue::Footstep, "step-wood-"),
            (Cue::LadderKnock, "ladder-knock-"),
            (Cue::LadderSetDown, "ladder-set-down"),
            (Cue::LadderCreak, "ladder-creak-"),
            (Cue::BucketKnockedOver, "bucket"),
            (Cue::Victory, "victory-fanfare"),
            (Cue::Defeat, "losing-phrase"),
        ];
        for (cue, name) in cues {
            let mut chooser = EffectChooser::default();
            let effect = chooser
                .choose(cue, 5.0, &scores, &mut || 0.3)
                .expect("something plays");
            assert!(effect.name.starts_with(name), "{cue:?}: {}", effect.name);
        }
    }

    #[test]
    fn the_tunes_start_after_a_moment_and_need_their_melodies() {
        let scores = scores();
        let mut chooser = EffectChooser::default();
        let fanfare = jingle_of(chooser.choose(Cue::Victory, 5.0, &scores, &mut || 0.0));
        assert!((fanfare[0].time() - 5.1).abs() < 1e-9);
        let phrase = jingle_of(chooser.choose(Cue::Defeat, 5.0, &scores, &mut || 0.0));
        assert!((phrase[0].time() - 5.4).abs() < 1e-9);
        let none = Scores::default();
        assert_eq!(chooser.choose(Cue::Victory, 9.0, &none, &mut || 0.0), None);
        assert_eq!(chooser.choose(Cue::Defeat, 9.0, &none, &mut || 0.0), None);
    }
}
