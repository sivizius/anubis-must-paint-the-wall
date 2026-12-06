//! Simple synthesised instruments, in the spirit of ancient Egyptian music: a
//! plucked oud (or lyre), a reed flute (ney), a horn, a frame drum, and a drone.

use wasm_bindgen::prelude::*;
use web_sys::{AudioNode, BiquadFilterType, GainNode, OscillatorNode, OscillatorType};

use super::arrangement::{Drum, MusicEvent, Voice};
use super::output::{AudioOutput, held_envelope, pluck_envelope, ramp_to};
use super::score::frequency;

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

const OUD_LEVEL: f32 = 0.32;
const OUD_ATTACK: f64 = 0.004;
/// The pluck rings shorter for short notes, at most this long (time constant).
const OUD_LONGEST_DECAY: f64 = 0.45;
/// The string is damped this quickly at the end of the note.
const OUD_DAMPING: f64 = 0.08;
/// The brightness of the pluck, a multiple of the note's frequency, fading to `OUD_BODY`.
const OUD_BRIGHTNESS: f64 = 8.0;
const OUD_BODY: f64 = 2.5;
const OUD_BRIGHTNESS_DECAY: f64 = 0.12;

fn play_oud(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + OUD_DAMPING * 3.0;
    let envelope = output.gain(0.0, destination)?;
    let decay = (note.duration * 0.6).clamp(0.12, OUD_LONGEST_DECAY);
    pluck_envelope(
        &envelope.gain(),
        note.time,
        OUD_LEVEL * note.velocity,
        OUD_ATTACK,
        decay,
    );
    damp(&envelope, end, OUD_DAMPING);
    let tone = output.filter(BiquadFilterType::Lowpass, 0.0, 3.0, &envelope)?;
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
    second.detune().set_value(7.0);
    Ok(())
}

/// Lets the envelope fall to silence from `end` on, within about `seconds`.
fn damp(envelope: &GainNode, end: f64, seconds: f64) {
    let _ = envelope.gain().set_target_at_time(0.0, end, seconds / 3.0);
}

// ---- Ney ----------------------------------------------------------------------------

const NEY_LEVEL: f32 = 0.24;
const NEY_ATTACK: f64 = 0.07;
const NEY_RELEASE: f64 = 0.12;
const NEY_CUTOFF: f32 = 2600.0;
/// The breath at the start of a note.
const NEY_BREATH_LEVEL: f32 = 0.05;
const NEY_BREATH_SECONDS: f64 = 0.09;
const NEY_BREATH_FREQUENCY: f32 = 1800.0;
const VIBRATO_RATE: f64 = 5.2;
const NEY_VIBRATO_CENTS: f32 = 9.0;

fn play_ney(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + NEY_RELEASE + 0.02;
    let envelope = output.gain(0.0, destination)?;
    held_envelope(
        &envelope.gain(),
        note.time,
        end,
        NEY_LEVEL * note.velocity,
        NEY_ATTACK,
        NEY_RELEASE,
    );
    let tone = output.filter(BiquadFilterType::Lowpass, NEY_CUTOFF, 0.7, &envelope)?;
    let main = output.oscillator(
        OscillatorType::Triangle,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    let overtone_level = output.gain(0.12, &tone)?;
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
        0.01,
        NEY_BREATH_SECONDS / 3.0,
    );
    let breath = output.filter(
        BiquadFilterType::Bandpass,
        NEY_BREATH_FREQUENCY,
        0.8,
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

const HORN_LEVEL: f32 = 0.2;
const HORN_ATTACK: f64 = 0.035;
const HORN_RELEASE: f64 = 0.1;
/// The horn opens up (brightens) at the start of each note, as multiples of its frequency.
const HORN_CLOSED: f64 = 1.5;
const HORN_OPEN: f64 = 6.0;
const HORN_SUSTAIN: f64 = 4.0;
const HORN_VIBRATO_CENTS: f32 = 5.0;

fn play_horn(
    output: &AudioOutput,
    destination: &AudioNode,
    note: &NoteToPlay,
) -> Result<(), JsValue> {
    let end = note.time + note.duration;
    let stop = end + HORN_RELEASE + 0.02;
    let envelope = output.gain(0.0, destination)?;
    held_envelope(
        &envelope.gain(),
        note.time,
        end,
        HORN_LEVEL * note.velocity,
        HORN_ATTACK,
        HORN_RELEASE,
    );
    let tone = output.filter(BiquadFilterType::Lowpass, 0.0, 1.2, &envelope)?;
    let cutoff = tone.frequency();
    let _ = cutoff.set_value_at_time((note.frequency * HORN_CLOSED) as f32, note.time);
    let _ = cutoff
        .linear_ramp_to_value_at_time((note.frequency * HORN_OPEN) as f32, note.time + HORN_ATTACK);
    let _ = cutoff.set_target_at_time(
        (note.frequency * HORN_SUSTAIN) as f32,
        note.time + HORN_ATTACK,
        0.1,
    );
    let main = output.oscillator(
        OscillatorType::Sawtooth,
        note.frequency,
        &tone,
        note.time,
        stop,
    )?;
    let reed_level = output.gain(0.35, &tone)?;
    let reed = output.oscillator(
        OscillatorType::Square,
        note.frequency,
        &reed_level,
        note.time,
        stop,
    )?;
    reed.detune().set_value(-6.0);
    add_vibrato(output, &[&main, &reed], HORN_VIBRATO_CENTS, note.time, stop)
}

// ---- Frame drum ---------------------------------------------------------------------

/// The dum: a low thump whose pitch drops, with a little slap of the skin.
const DUM_LEVEL: f32 = 0.7;
const DUM_FROM_HZ: f32 = 120.0;
const DUM_TO_HZ: f32 = 52.0;
const DUM_PITCH_DROP: f64 = 0.12;
const DUM_DECAY: f64 = 0.09;
const DUM_SLAP_LEVEL: f32 = 0.15;
/// The tak: a short, bright click at the rim, with the ring of the frame.
const TAK_LEVEL: f32 = 0.45;
const TAK_FREQUENCY: f32 = 2800.0;
const TAK_DECAY: f64 = 0.022;
const TAK_RING_HZ: f64 = 640.0;
const TAK_RING_LEVEL: f32 = 0.12;

fn play_dum(
    output: &AudioOutput,
    destination: &AudioNode,
    time: f64,
    velocity: f32,
) -> Result<(), JsValue> {
    let stop = time + DUM_DECAY * 6.0;
    let envelope = output.gain(0.0, destination)?;
    pluck_envelope(
        &envelope.gain(),
        time,
        DUM_LEVEL * velocity,
        0.003,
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
        0.002,
        0.015,
    );
    let slap = output.filter(BiquadFilterType::Lowpass, 500.0, 0.7, &slap_level)?;
    output.noise(&slap, time, 0.06)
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
        0.001,
        TAK_DECAY,
    );
    let click = output.filter(BiquadFilterType::Bandpass, TAK_FREQUENCY, 1.5, &envelope)?;
    output.noise(&click, time, TAK_DECAY * 6.0)?;

    let ring_level = output.gain(0.0, destination)?;
    pluck_envelope(
        &ring_level.gain(),
        time,
        TAK_RING_LEVEL * velocity,
        0.001,
        0.03,
    );
    output.oscillator(
        OscillatorType::Triangle,
        TAK_RING_HZ,
        &ring_level,
        time,
        time + 0.2,
    )?;
    Ok(())
}

// ---- Drone --------------------------------------------------------------------------

const DRONE_LEVEL: f32 = 0.09;
const DRONE_FADE_IN: f64 = 1.5;
const DRONE_FADE_OUT: f64 = 1.2;
/// The drone's brightness: warm by day, darker after sunset.
const DRONE_CUTOFF: f32 = 750.0;
const DARK_DRONE_CUTOFF: f32 = 380.0;
/// Intervals above the root: the fifth and the octave; the dark drone adds the octave below.
const DRONE_INTERVALS: [f64; 3] = [0.0, 7.0, 12.0];
const DARK_DRONE_INTERVAL: f64 = -12.0;
/// After sunset, the drone swells slowly.
const DARK_SWELL_RATE: f64 = 0.3;
const DARK_SWELL_DEPTH: f32 = 0.04;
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
        let tone = output.filter(BiquadFilterType::Lowpass, cutoff, 0.8, &level)?;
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
            oscillator.detune().set_value(index as f32 * 3.0 - 4.0);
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
