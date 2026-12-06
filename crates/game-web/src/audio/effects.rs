//! Plays the sound effects: the recordings of the cat, the steps and the
//! ladder, the purring loop, and the tunes at the end of the day.

use js_sys::Math;
use wasm_bindgen::prelude::*;
use web_sys::{
    AudioBufferSourceNode, AudioNode, AudioScheduledSourceNode, BiquadFilterType, GainNode,
};

use super::cues::Cue;
use super::instruments::play;
use super::jingles::{losing_phrase, victory_fanfare};
use super::library::Library;
use super::output::{AudioOutput, ramp_to};
use super::samples::{
    CREAKS, FOOTSTEPS, KNOCKS, MEOWS, PURR_LOOP_SECONDS, Sample, purr_loop_start,
};
use super::score::Piece;

/// Volumes of the recordings, within the effects bus.
const MEOW_VOLUME: f32 = 0.7;
const FOOTSTEP_VOLUME: f32 = 0.4;
const LADDER_KNOCK_VOLUME: f32 = 0.35;
const LADDER_SET_DOWN_VOLUME: f32 = 0.55;
const LADDER_CREAK_VOLUME: f32 = 0.25;
const BUCKET_VOLUME: f32 = 0.7;
const PURR_VOLUME: f32 = 0.5;
const JINGLE_VOLUME: f32 = 0.8;

/// The footsteps are very short clicks of wood: a copy an octave and a half lower,
/// through a low-pass filter, gives them the body of a foot on the floor.
const FOOTSTEP_BODY_RATE: f32 = 0.35;
const FOOTSTEP_BODY_CUTOFF: f32 = 420.0;
const FOOTSTEP_BODY_VOLUME: f32 = 1.2;
/// The click itself is softened a little, too.
const FOOTSTEP_CUTOFF: f32 = 2800.0;
/// Pitch varies a little from step to step, so that they don't sound mechanical.
const PITCH_VARIATION: f64 = 0.08;
/// The bucket falling over: the plank sound, lower and slower.
const BUCKET_RATE: f32 = 0.7;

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

/// Plays effects, remembering what it played last.
#[derive(Default)]
pub struct EffectsPlayer {
    /// When each cue was last played, on the audio clock.
    last_played: [Option<f64>; CUE_COUNT],
    /// The recording picked last for each cue, so that it is not picked twice in a row.
    last_sample: [Option<Sample>; CUE_COUNT],
    purr: Option<Purr>,
}

impl EffectsPlayer {
    /// Plays `cue`; returns the name of what was played, for the debug log.
    pub fn play(
        &mut self,
        output: &AudioOutput,
        library: &Library,
        cue: Cue,
    ) -> Option<&'static str> {
        let now = output.now();
        let index = cue_index(cue);
        if self.last_played[index].is_some_and(|last| now - last < shortest_repeat(cue)) {
            return None;
        }
        let played = self.play_now(output, library, cue, now)?;
        self.last_played[index] = Some(now);
        Some(played)
    }

    fn play_now(
        &mut self,
        output: &AudioOutput,
        library: &Library,
        cue: Cue,
        now: f64,
    ) -> Option<&'static str> {
        let bus: AudioNode = output.effects.clone().into();
        match cue {
            Cue::Meow => self.play_one_of(output, library, cue, &MEOWS, MEOW_VOLUME, 1.0),
            Cue::Footstep => {
                let sample = self.pick(cue, &FOOTSTEPS);
                let buffer = library.sample(sample)?;
                play_footstep(output, &buffer, now).ok()?;
                Some(sample.name())
            }
            Cue::LadderKnock => {
                self.play_one_of(output, library, cue, &KNOCKS, LADDER_KNOCK_VOLUME, 1.0)
            }
            Cue::LadderCreak => {
                self.play_one_of(output, library, cue, &CREAKS, LADDER_CREAK_VOLUME, 1.0)
            }
            Cue::LadderSetDown => play_sample(
                output,
                library,
                Sample::LadderSetDown,
                LADDER_SET_DOWN_VOLUME,
                1.0,
            ),
            Cue::BucketKnockedOver => play_sample(
                output,
                library,
                Sample::LadderSetDown,
                BUCKET_VOLUME,
                BUCKET_RATE,
            )
            .map(|_| "bucket"),
            Cue::Victory => {
                let march = library.score(Piece::AidaTriumphalMarch)?;
                play_jingle(output, &bus, &victory_fanfare(&march, now + 0.1)).ok()?;
                Some("victory-fanfare")
            }
            Cue::Defeat => {
                let song = library.score(Piece::AshikRaAMubtelee)?;
                // After the bucket's crash, or as night falls.
                play_jingle(output, &bus, &losing_phrase(&song, now + 0.4)).ok()?;
                Some("losing-phrase")
            }
        }
    }

    /// Picks a recording of `choices` at random, but not the one picked last time.
    fn pick(&mut self, cue: Cue, choices: &[Sample]) -> Sample {
        let last = self.last_sample[cue_index(cue)];
        let candidates: Vec<_> = choices
            .iter()
            .filter(|&&sample| Some(sample) != last)
            .collect();
        let index = (Math::random() * candidates.len() as f64) as usize;
        let sample = **candidates.get(index).unwrap_or(&&choices[0]);
        self.last_sample[cue_index(cue)] = Some(sample);
        sample
    }

    fn play_one_of(
        &mut self,
        output: &AudioOutput,
        library: &Library,
        cue: Cue,
        choices: &[Sample],
        volume: f32,
        rate: f32,
    ) -> Option<&'static str> {
        let sample = self.pick(cue, choices);
        play_sample(output, library, sample, volume, rate)
    }

    /// Fades the purr to `level` (0 to 1), starting it if needed; returns a log entry when it starts or stops.
    pub fn set_purr(
        &mut self,
        output: &AudioOutput,
        library: &Library,
        level: f64,
    ) -> Option<&'static str> {
        let volume = PURR_VOLUME * level as f32;
        match (&mut self.purr, level > 0.0) {
            (Some(purr), true) => {
                purr.fade_to(output, volume);
                None
            }
            (Some(_), false) => {
                self.purr.take()?.stop(output);
                Some("purr-stop")
            }
            (None, true) => {
                self.purr = Purr::start(output, library, volume).ok();
                self.purr.as_ref().map(|_| "purr-start")
            }
            (None, false) => None,
        }
    }

    pub fn is_purring(&self) -> bool {
        self.purr.is_some()
    }
}

/// A recording at `volume` and playback `rate`, with a little random variation of pitch.
fn play_sample(
    output: &AudioOutput,
    library: &Library,
    sample: Sample,
    volume: f32,
    rate: f32,
) -> Option<&'static str> {
    let buffer = library.sample(sample)?;
    let level = output.gain(volume, &output.effects).ok()?;
    let source = output.buffer_source(&buffer, &level).ok()?;
    source.playback_rate().set_value(rate * varied_pitch());
    source.start().ok()?;
    Some(sample.name())
}

fn varied_pitch() -> f32 {
    (1.0 + (Math::random() - 0.5) * PITCH_VARIATION) as f32
}

/// A footstep: the softened click, and the low body under it.
fn play_footstep(
    output: &AudioOutput,
    buffer: &web_sys::AudioBuffer,
    now: f64,
) -> Result<(), JsValue> {
    let rate = varied_pitch();
    let level = output.gain(FOOTSTEP_VOLUME, &output.effects)?;
    let click_tone = output.filter(BiquadFilterType::Lowpass, FOOTSTEP_CUTOFF, 0.7, &level)?;
    let click = output.buffer_source(buffer, &click_tone)?;
    click.playback_rate().set_value(rate);
    click.start_with_when(now)?;

    let body_level = output.gain(FOOTSTEP_BODY_VOLUME, &level)?;
    let body_tone = output.filter(
        BiquadFilterType::Lowpass,
        FOOTSTEP_BODY_CUTOFF,
        1.0,
        &body_level,
    )?;
    let body = output.buffer_source(buffer, &body_tone)?;
    body.playback_rate().set_value(rate * FOOTSTEP_BODY_RATE);
    body.start_with_when(now)
}

fn play_jingle(
    output: &AudioOutput,
    bus: &AudioNode,
    events: &[super::arrangement::MusicEvent],
) -> Result<(), JsValue> {
    let level = output.gain(JINGLE_VOLUME, bus)?;
    for event in events {
        play(output, &level, event)?;
    }
    Ok(())
}

/// The purring loop, fading in and out.
struct Purr {
    source: AudioBufferSourceNode,
    level: GainNode,
    /// The volume it is fading (or faded) to.
    volume: f32,
}

const PURR_FADE_IN: f64 = 0.5;
const PURR_FADE: f64 = 0.3;

impl Purr {
    fn start(output: &AudioOutput, library: &Library, volume: f32) -> Result<Self, JsValue> {
        let buffer = library.sample(Sample::PurrLoop).ok_or("not loaded")?;
        let level = output.gain(0.0, &output.effects)?;
        let source = output.buffer_source(&buffer, &level)?;
        let loop_start = purr_loop_start(buffer.duration());
        source.set_loop(true);
        source.set_loop_start(loop_start);
        source.set_loop_end(loop_start + PURR_LOOP_SECONDS);
        let now = output.now();
        // Start somewhere in the loop, so that it doesn't always begin the same way.
        let offset = loop_start + Math::random() * PURR_LOOP_SECONDS;
        source.start_with_when_and_grain_offset(now, offset)?;
        ramp_to(&level.gain(), volume, now, PURR_FADE_IN);
        Ok(Self {
            source,
            level,
            volume,
        })
    }

    /// Fades to `volume`, if that is a change (from carrying to petting, or back).
    fn fade_to(&mut self, output: &AudioOutput, volume: f32) {
        if (self.volume - volume).abs() > 1e-3 {
            self.volume = volume;
            ramp_to(&self.level.gain(), volume, output.now(), PURR_FADE);
        }
    }

    fn stop(self, output: &AudioOutput) {
        let now = output.now();
        ramp_to(&self.level.gain(), 0.0, now, PURR_FADE);
        let source: &AudioScheduledSourceNode = &self.source;
        let _ = source.stop_with_when(now + PURR_FADE + 0.05);
    }
}
