//! Plays the sound effects that `game_audio::effects` chooses: the recordings
//! of the cat, the steps and the ladder, the tunes at the end of the day, and
//! the purring loop.

use game_audio::Cue;
use game_audio::effects::{
    EffectChooser, FOOTSTEP_BODY_CUTOFF, FOOTSTEP_BODY_Q, FOOTSTEP_BODY_RATE, FOOTSTEP_BODY_VOLUME,
    FOOTSTEP_CUTOFF, FOOTSTEP_Q, FOOTSTEP_VOLUME, JINGLE_VOLUME, Playback,
};
use game_audio::purr::{PURR_FADE, PURR_FADE_IN, PURR_STOP_MARGIN, PurrChange, purr_change};
use game_audio::samples::{PURR_LOOP_SECONDS, Sample, purr_loop_start};
use game_audio::{MusicEvent, Scores};
use js_sys::Math;
use wasm_bindgen::prelude::*;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioNode, AudioScheduledSourceNode, BiquadFilterType,
    GainNode,
};

use super::instruments::play;
use super::library::Library;
use super::output::{AudioOutput, ramp_to};

/// Plays effects, remembering what it played last.
#[derive(Default)]
pub struct EffectsPlayer {
    chooser: EffectChooser,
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
        let effect = library.with_scores(|scores: &Scores| {
            self.chooser
                .choose(cue, now, scores, &mut || Math::random())
        })?;
        match effect.playback {
            Playback::Sample {
                sample,
                volume,
                rate,
            } => play_sample(output, &library.sample(sample)?, volume, rate).ok()?,
            Playback::Footstep { sample, rate } => {
                play_footstep(output, &library.sample(sample)?, rate, now).ok()?;
            }
            Playback::Jingle(events) => {
                let bus: AudioNode = output.effects.clone().into();
                play_jingle(output, &bus, &events).ok()?;
            }
        }
        self.chooser.played(cue, now);
        Some(effect.name)
    }

    /// Fades the purr to `level` (0 to 1), starting it if needed; returns a log entry when it starts or stops.
    pub fn set_purr(
        &mut self,
        output: &AudioOutput,
        library: &Library,
        level: f64,
    ) -> Option<&'static str> {
        match purr_change(self.purr.as_ref().map(|purr| purr.volume), level)? {
            PurrChange::FadeTo(volume) => {
                if let Some(purr) = &mut self.purr {
                    purr.fade_to(output, volume);
                }
                None
            }
            PurrChange::Stop => {
                self.purr.take()?.stop(output);
                Some("purr-stop")
            }
            PurrChange::Start(volume) => {
                self.purr = Purr::start(output, library, volume).ok();
                self.purr.as_ref().map(|_| "purr-start")
            }
        }
    }

    pub fn is_purring(&self) -> bool {
        self.purr.is_some()
    }
}

/// A recording at `volume` and playback `rate`.
fn play_sample(
    output: &AudioOutput,
    buffer: &AudioBuffer,
    volume: f32,
    rate: f32,
) -> Result<(), JsValue> {
    let level = output.gain(volume, &output.effects)?;
    let source = output.buffer_source(buffer, &level)?;
    source.playback_rate().set_value(rate);
    source.start()
}

/// A footstep: the softened click, and the low body under it.
fn play_footstep(
    output: &AudioOutput,
    buffer: &AudioBuffer,
    rate: f32,
    now: f64,
) -> Result<(), JsValue> {
    let level = output.gain(FOOTSTEP_VOLUME, &output.effects)?;
    let click_tone = output.filter(
        BiquadFilterType::Lowpass,
        FOOTSTEP_CUTOFF,
        FOOTSTEP_Q,
        &level,
    )?;
    let click = output.buffer_source(buffer, &click_tone)?;
    click.playback_rate().set_value(rate);
    click.start_with_when(now)?;

    let body_level = output.gain(FOOTSTEP_BODY_VOLUME, &level)?;
    let body_tone = output.filter(
        BiquadFilterType::Lowpass,
        FOOTSTEP_BODY_CUTOFF,
        FOOTSTEP_BODY_Q,
        &body_level,
    )?;
    let body = output.buffer_source(buffer, &body_tone)?;
    body.playback_rate().set_value(rate * FOOTSTEP_BODY_RATE);
    body.start_with_when(now)
}

fn play_jingle(
    output: &AudioOutput,
    bus: &AudioNode,
    events: &[MusicEvent],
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

    /// Fades to `volume` (from carrying to petting, or back).
    fn fade_to(&mut self, output: &AudioOutput, volume: f32) {
        self.volume = volume;
        ramp_to(&self.level.gain(), volume, output.now(), PURR_FADE);
    }

    fn stop(self, output: &AudioOutput) {
        let now = output.now();
        ramp_to(&self.level.gain(), 0.0, now, PURR_FADE);
        let source: &AudioScheduledSourceNode = &self.source;
        let _ = source.stop_with_when(now + PURR_FADE + PURR_STOP_MARGIN);
    }
}
