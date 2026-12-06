//! The synthesised instruments of `game_audio::instruments`, built from Web
//! Audio nodes: a plucked oud (or lyre), a reed flute (ney), a horn, a frame
//! drum, and a drone.

use game_audio::instruments::*;
use game_audio::{Drum, MusicEvent, Voice, frequency};
use wasm_bindgen::prelude::*;
use web_sys::{AudioNode, BiquadFilterType, GainNode, OscillatorNode, OscillatorType};

use super::output::{AudioOutput, held_envelope, pluck_envelope, ramp_to};

/// Plays a note or a drum stroke into `destination`. A piece's start is the
/// player's business (it changes the drone), so it is ignored here.
pub fn play(
    output: &AudioOutput,
    destination: &AudioNode,
    event: &MusicEvent,
) -> Result<(), JsValue> {
    match *event {
        MusicEvent::Note {
            time,
            pitch,
            duration,
            voice,
            velocity,
        } => {
            let note = NoteToPlay {
                time,
                frequency: frequency(f64::from(pitch)),
                duration,
                velocity: velocity as f32,
            };
            match voice {
                Voice::Oud => play_oud(output, destination, &note),
                Voice::Ney => play_ney(output, destination, &note),
                Voice::Horn => play_horn(output, destination, &note),
            }
        }
        MusicEvent::Drum {
            time,
            drum,
            velocity,
        } => match drum {
            Drum::Dum => play_dum(output, destination, time, velocity as f32),
            Drum::Tak => play_tak(output, destination, time, velocity as f32),
        },
        MusicEvent::PieceStart { .. } => Ok(()),
    }
}

struct NoteToPlay {
    time: f64,
    frequency: f64,
    duration: f64,
    velocity: f32,
}

// ---- Oud ----------------------------------------------------------------------------

fn play_oud(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + OUD_DAMPING * 3.0;
    let envelope = output.gain(0.0, destination)?;
    pluck_envelope(
        &envelope.gain(),
        note.time,
        OUD_LEVEL * note.velocity,
        OUD_ATTACK,
        oud_decay(note.duration),
    );
    damp(&envelope, end, OUD_DAMPING);
    let tone = output.filter(BiquadFilterType::Lowpass, 0.0, OUD_FILTER_Q, &envelope)?;
    let cutoff = tone.frequency();
    let _ = cutoff.set_value_at_time((note.frequency * OUD_BRIGHTNESS) as f32, note.time);
    let _ = cutoff.set_target_at_time(
        (note.frequency * OUD_BODY) as f32,
        note.time,
        OUD_BRIGHTNESS_DECAY,
    );
    output.oscillator(
        OscillatorType::Sawtooth,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    // A second string, a little out of tune, as on a double-strung oud.
    let second = output.oscillator(
        OscillatorType::Triangle,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    second.detune().set_value(OUD_SECOND_STRING_CENTS);
    Ok(())
}

/// Lets the envelope fall to silence from `end` on, within about `seconds`.
fn damp(envelope: &GainNode, end: f64, seconds: f64) {
    let _ = envelope.gain().set_target_at_time(0.0, end, seconds / 3.0);
}

// ---- Ney ----------------------------------------------------------------------------

fn play_ney(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + NEY_RELEASE + HELD_NOTE_TAIL;
    let envelope = output.gain(0.0, destination)?;
    held_envelope(
        &envelope.gain(),
        note.time,
        end,
        NEY_LEVEL * note.velocity,
        NEY_ATTACK,
        NEY_RELEASE,
    );
    let tone = output.filter(
        BiquadFilterType::Lowpass,
        NEY_CUTOFF,
        NEY_FILTER_Q,
        &envelope,
    )?;
    let main = output.oscillator(
        OscillatorType::Triangle,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    let overtone_level = output.gain(NEY_OVERTONE_LEVEL, &tone)?;
    let overtone = output.oscillator(
        OscillatorType::Sine,
        note.frequency * 2.0,
        &overtone_level,
        note.time,
        stop,
    )?;
    add_vibrato(
        output,
        &[&main, &overtone],
        NEY_VIBRATO_CENTS,
        note.time,
        stop,
    )?;

    let breath_level = output.gain(0.0, destination)?;
    pluck_envelope(
        &breath_level.gain(),
        note.time,
        NEY_BREATH_LEVEL * note.velocity,
        NEY_BREATH_ATTACK,
        NEY_BREATH_SECONDS / 3.0,
    );
    let breath = output.filter(
        BiquadFilterType::Bandpass,
        NEY_BREATH_FREQUENCY,
        NEY_BREATH_Q,
        &breath_level,
    )?;
    output.noise(&breath, note.time, NEY_BREATH_SECONDS)
}

/// A slow wobble of the pitch of `oscillators`, by `cents`.
fn add_vibrato(
    output: &AudioOutput,
    oscillators: &[&OscillatorNode],
    cents: f32,
    start: f64,
    stop: f64,
) -> Result<(), JsValue> {
    let depth = output.context.create_gain()?;
    depth.gain().set_value(cents);
    for oscillator in oscillators {
        depth.connect_with_audio_param(&oscillator.detune())?;
    }
    output.oscillator(OscillatorType::Sine, VIBRATO_RATE, &depth, start, stop)?;
    Ok(())
}

// ---- Horn ---------------------------------------------------------------------------

fn play_horn(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + HORN_RELEASE + HELD_NOTE_TAIL;
    let envelope = output.gain(0.0, destination)?;
    held_envelope(
        &envelope.gain(),
        note.time,
        end,
        HORN_LEVEL * note.velocity,
        HORN_ATTACK,
        HORN_RELEASE,
    );
    let tone = output.filter(BiquadFilterType::Lowpass, 0.0, HORN_FILTER_Q, &envelope)?;
    let cutoff = tone.frequency();
    let _ = cutoff.set_value_at_time((note.frequency * HORN_CLOSED) as f32, note.time);
    let _ = cutoff
        .linear_ramp_to_value_at_time((note.frequency * HORN_OPEN) as f32, note.time + HORN_ATTACK);
    let _ = cutoff.set_target_at_time(
        (note.frequency * HORN_SUSTAIN) as f32,
        note.time + HORN_ATTACK,
        HORN_CLOSING,
    );
    let main = output.oscillator(
        OscillatorType::Sawtooth,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    let reed_level = output.gain(HORN_REED_LEVEL, &tone)?;
    let reed = output.oscillator(
        OscillatorType::Square,
        note.frequency,
        &reed_level,
        note.time,
        stop,
    )?;
    reed.detune().set_value(HORN_REED_CENTS);
    add_vibrato(output, &[&main, &reed], HORN_VIBRATO_CENTS, note.time, stop)
}

// ---- Frame drum ---------------------------------------------------------------------

fn play_dum(
    output: &AudioOutput,
    destination: &AudioNode,
    time: f64,
    velocity: f32,
) -> Result<(), JsValue> {
    let stop = time + DUM_DECAY * DUM_LENGTH_IN_DECAYS;
    let envelope = output.gain(0.0, destination)?;
    pluck_envelope(
        &envelope.gain(),
        time,
        DUM_LEVEL * velocity,
        DUM_ATTACK,
        DUM_DECAY,
    );
    let thump = output.oscillator(
        OscillatorType::Sine,
        f64::from(DUM_FROM_HZ),
        &envelope,
        time,
        stop,
    )?;
    let _ = thump.frequency().set_value_at_time(DUM_FROM_HZ, time);
    let _ = thump
        .frequency()
        .exponential_ramp_to_value_at_time(DUM_TO_HZ, time + DUM_PITCH_DROP);

    let slap_level = output.gain(0.0, destination)?;
    pluck_envelope(
        &slap_level.gain(),
        time,
        DUM_SLAP_LEVEL * velocity,
        DUM_SLAP_ATTACK,
        DUM_SLAP_DECAY,
    );
    let slap = output.filter(
        BiquadFilterType::Lowpass,
        DUM_SLAP_CUTOFF,
        DUM_SLAP_Q,
        &slap_level,
    )?;
    output.noise(&slap, time, DUM_SLAP_SECONDS)
}

fn play_tak(
    output: &AudioOutput,
    destination: &AudioNode,
    time: f64,
    velocity: f32,
) -> Result<(), JsValue> {
    let envelope = output.gain(0.0, destination)?;
    pluck_envelope(
        &envelope.gain(),
        time,
        TAK_LEVEL * velocity,
        TAK_ATTACK,
        TAK_DECAY,
    );
    let click = output.filter(BiquadFilterType::Bandpass, TAK_FREQUENCY, TAK_Q, &envelope)?;
    output.noise(&click, time, TAK_DECAY * TAK_LENGTH_IN_DECAYS)?;

    let ring_level = output.gain(0.0, destination)?;
    pluck_envelope(
        &ring_level.gain(),
        time,
        TAK_RING_LEVEL * velocity,
        TAK_ATTACK,
        TAK_RING_DECAY,
    );
    output.oscillator(
        OscillatorType::Triangle,
        TAK_RING_HZ,
        &ring_level,
        time,
        time + TAK_RING_SECONDS,
    )?;
    Ok(())
}

// ---- Drone --------------------------------------------------------------------------

/// Oscillators have to be stopped at some time; the drone is stopped long before.
const DRONE_LONGEST: f64 = 3600.0;

/// A sustained drone on a root note, until stopped.
pub struct Drone {
    level: GainNode,
    oscillators: Vec<OscillatorNode>,
}

impl Drone {
    /// Starts a drone on `root` (MIDI) at `time`, fading in.
    pub fn start(
        output: &AudioOutput,
        destination: &AudioNode,
        time: f64,
        root: i32,
        dark: bool,
    ) -> Result<Self, JsValue> {
        let level = output.gain(0.0, destination)?;
        let _ = level.gain().set_value_at_time(0.0, time);
        let _ = level
            .gain()
            .linear_ramp_to_value_at_time(DRONE_LEVEL, time + DRONE_FADE_IN);
        let cutoff = if dark {
            DARK_DRONE_CUTOFF
        } else {
            DRONE_CUTOFF
        };
        let tone = output.filter(BiquadFilterType::Lowpass, cutoff, DRONE_FILTER_Q, &level)?;
        let mut intervals = DRONE_INTERVALS.to_vec();
        if dark {
            intervals.push(DARK_DRONE_INTERVAL);
        }
        let stop = time + DRONE_LONGEST;
        let mut oscillators = Vec::new();
        for (index, interval) in intervals.into_iter().enumerate() {
            let pitch = frequency(f64::from(root) + interval);
            let oscillator =
                output.oscillator(OscillatorType::Sawtooth, pitch, &tone, time, stop)?;
            // Slightly out of tune with each other, so the drone beats gently.
            oscillator.detune().set_value(drone_detune(index));
            oscillators.push(oscillator);
        }
        if dark {
            let swell = output.context.create_gain()?;
            swell.gain().set_value(DARK_SWELL_DEPTH);
            swell.connect_with_audio_param(&level.gain())?;
            let lfo =
                output.oscillator(OscillatorType::Sine, DARK_SWELL_RATE, &swell, time, stop)?;
            oscillators.push(lfo);
        }
        Ok(Self { level, oscillators })
    }

    /// Fades the drone out from `time` on.
    pub fn stop(&self, now: f64, time: f64) {
        let start = time.max(now);
        let gain = self.level.gain();
        if start > now {
            let _ = gain.cancel_scheduled_values(start);
            let _ = gain.set_target_at_time(0.0, start, DRONE_FADE_OUT / 4.0);
        } else {
            ramp_to(&gain, 0.0, now, DRONE_FADE_OUT);
        }
        for oscillator in &self.oscillators {
            let _ = oscillator.stop_with_when(start + DRONE_FADE_OUT + 0.1);
        }
    }
}
