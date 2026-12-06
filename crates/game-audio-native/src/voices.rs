//! The sounds the synthesiser plays, each built like its Web Audio graph in
//! `game-web`, from the numbers in `game_audio::instruments`: the oud, the ney,
//! the horn, the two strokes of the frame drum, the drone, and the recordings.
//!
//! Everything here is plain data of a fixed size: a sound is started, played
//! and ended in the audio callback without allocating.

use game_audio::effects::{
    FOOTSTEP_BODY_CUTOFF, FOOTSTEP_BODY_Q, FOOTSTEP_BODY_RATE, FOOTSTEP_BODY_VOLUME,
    FOOTSTEP_CUTOFF, FOOTSTEP_Q, FOOTSTEP_VOLUME,
};
use game_audio::instruments::*;
use game_audio::purr::{PURR_FADE, PURR_FADE_IN, PURR_STOP_MARGIN};
use game_audio::samples::Sample;
use game_audio::{Drum, Voice as Instrument, frequency};

use crate::dsp::{Biquad, FilterKind, Noise, Oscillator, Wave, detuned};
use crate::param::Param;
use crate::recordings::{Recording, Recordings};

/// Filters that move are retuned this often (in samples), like Web Audio's control rate.
const RETUNE_EVERY: u32 = 16;
/// Drone oscillators stop this long after the drone faded out.
const DRONE_STOP_MARGIN: f64 = 0.1;

/// What a sound needs from the synthesiser while it plays.
pub struct Context<'a> {
    pub sample_rate: f64,
    pub noise: &'a Noise,
    pub recordings: &'a Recordings,
}

/// An envelope: up to `peak` in `attack` from `start`, then towards silence with time constant `decay`.
fn pluck(start: f64, peak: f32, attack: f64, decay: f64) -> Param {
    let mut envelope = Param::new(0.0);
    envelope
        .set_at(0.0, start)
        .linear_to(peak, start + attack)
        .target_at(0.0, start + attack, decay);
    envelope
}

/// An envelope: up to `level` in `attack` from `start`, held until `end`, silent `release` later.
fn held(start: f64, end: f64, level: f32, attack: f64, release: f64) -> Param {
    let attack_end = start + attack.min((end - start) * 0.5);
    let release_start = end.max(attack_end);
    let mut envelope = Param::new(0.0);
    envelope
        .set_at(0.0, start)
        .linear_to(level, attack_end)
        .set_at(level, release_start)
        .linear_to(0.0, release_start + release);
    envelope
}

/// A stretch of the noise, from a random place, for a while.
#[derive(Clone, Copy, Debug, PartialEq)]
struct NoiseBurst {
    position: usize,
    remaining: usize,
}

impl NoiseBurst {
    fn new(offset: usize, seconds: f64, sample_rate: f64) -> Self {
        Self {
            position: offset,
            remaining: (seconds * sample_rate) as usize,
        }
    }

    fn next(&mut self, noise: &Noise) -> f32 {
        if self.remaining == 0 {
            return 0.0;
        }
        self.remaining -= 1;
        self.position += 1;
        noise.at(self.position)
    }
}

/// A slow wobble of pitch, in cents.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vibrato {
    oscillator: Oscillator,
    cents: f32,
}

impl Vibrato {
    fn new(cents: f32) -> Self {
        Self {
            oscillator: Oscillator::new(Wave::Sine),
            cents,
        }
    }

    fn next(&mut self, sample_rate: f64) -> f64 {
        f64::from(self.oscillator.next(VIBRATO_RATE, sample_rate) * self.cents)
    }
}

// ---- Instruments --------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oud {
    frequency: f64,
    envelope: Param,
    cutoff: Param,
    filter: Biquad,
    strings: [Oscillator; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ney {
    frequency: f64,
    envelope: Param,
    filter: Biquad,
    tone: Oscillator,
    overtone: Oscillator,
    vibrato: Vibrato,
    breath_envelope: Param,
    breath_filter: Biquad,
    breath: NoiseBurst,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horn {
    frequency: f64,
    envelope: Param,
    cutoff: Param,
    filter: Biquad,
    bell: Oscillator,
    reed: Oscillator,
    vibrato: Vibrato,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dum {
    envelope: Param,
    pitch: Param,
    thump: Oscillator,
    thump_stop: f64,
    slap_envelope: Param,
    slap_filter: Biquad,
    slap: NoiseBurst,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tak {
    envelope: Param,
    filter: Biquad,
    click: NoiseBurst,
    ring_envelope: Param,
    ring: Oscillator,
    ring_stop: f64,
}

/// The drone has the root, the fifth, the octave and, after sunset, the octave below.
const MOST_DRONE_TONES: usize = DRONE_INTERVALS.len() + 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drone {
    level: Param,
    filter: Biquad,
    frequencies: [f64; MOST_DRONE_TONES],
    tones: [Oscillator; MOST_DRONE_TONES],
    count: usize,
    /// After sunset, the level swells slowly.
    swell: Option<Oscillator>,
}

/// Plays a recording, resampled to the output's rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playhead {
    sample: Sample,
    position: f64,
    /// Samples of the recording per output sample.
    step: f64,
    /// Loops between these positions, if set.
    looping: Option<(f64, f64)>,
}

impl Playhead {
    fn new(sample: Sample, recording: &Recording, rate: f32, sample_rate: f64) -> Self {
        Self {
            sample,
            position: 0.0,
            step: f64::from(rate) * f64::from(recording.sample_rate) / sample_rate,
            looping: None,
        }
    }

    /// How long the recording lasts at this speed, in seconds.
    fn seconds(&self, recording: &Recording, sample_rate: f64) -> f64 {
        recording.samples.len() as f64 / self.step.max(1e-9) / sample_rate
    }

    fn next(&mut self, recordings: &Recordings) -> f32 {
        let samples = &recordings.get(self.sample).samples;
        let index = self.position as usize;
        let Some(&first) = samples.get(index) else {
            return 0.0;
        };
        let second = samples.get(index + 1).copied().unwrap_or(0.0);
        let fraction = (self.position - index as f64) as f32;
        self.position += self.step;
        if let Some((start, end)) = self.looping
            && self.position >= end
        {
            self.position = start + (self.position - end) % (end - start).max(1.0);
        }
        first + (second - first) * fraction
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footstep {
    click: Playhead,
    click_filter: Biquad,
    body: Playhead,
    body_filter: Biquad,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Purr {
    playhead: Playhead,
    level: Param,
}

/// A sound, with what it needs to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Oud(Oud),
    Ney(Ney),
    Horn(Horn),
    Dum(Dum),
    Tak(Tak),
    Drone(Drone),
    Recording(Playhead),
    Footstep(Footstep),
    Purr(Purr),
}

/// A sound and when it plays: from `start` until `end` on the audio clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playing {
    pub sound: Sound,
    pub start: f64,
    pub end: f64,
    /// A fixed volume on top of the sound's own.
    pub volume: f32,
    /// Counts samples, for retuning filters.
    tick: u32,
}

impl Playing {
    fn new(sound: Sound, start: f64, end: f64, volume: f32) -> Self {
        Self {
            sound,
            start,
            end,
            volume,
            tick: 0,
        }
    }

    /// A note of `instrument`.
    pub fn note(
        instrument: Instrument,
        time: f64,
        pitch: i32,
        duration: f64,
        velocity: f32,
        sample_rate: f64,
        noise_offset: usize,
    ) -> Self {
        let frequency = frequency(f64::from(pitch));
        let end = time + duration;
        match instrument {
            Instrument::Oud => {
                let mut envelope =
                    pluck(time, OUD_LEVEL * velocity, OUD_ATTACK, oud_decay(duration));
                envelope.target_at(0.0, end, OUD_DAMPING / 3.0);
                let mut cutoff = Param::new(0.0);
                cutoff
                    .set_at((frequency * OUD_BRIGHTNESS) as f32, time)
                    .target_at((frequency * OUD_BODY) as f32, time, OUD_BRIGHTNESS_DECAY);
                let oud = Oud {
                    frequency,
                    envelope,
                    cutoff,
                    filter: Biquad::new(
                        FilterKind::Lowpass,
                        frequency * OUD_BRIGHTNESS,
                        OUD_FILTER_Q,
                        sample_rate,
                    ),
                    strings: [
                        Oscillator::new(Wave::Sawtooth),
                        Oscillator::new(Wave::Triangle),
                    ],
                };
                Self::new(Sound::Oud(oud), time, end + OUD_DAMPING * 3.0, 1.0)
            }
            Instrument::Ney => {
                let ney = Ney {
                    frequency,
                    envelope: held(time, end, NEY_LEVEL * velocity, NEY_ATTACK, NEY_RELEASE),
                    filter: Biquad::new(
                        FilterKind::Lowpass,
                        f64::from(NEY_CUTOFF),
                        NEY_FILTER_Q,
                        sample_rate,
                    ),
                    tone: Oscillator::new(Wave::Triangle),
                    overtone: Oscillator::new(Wave::Sine),
                    vibrato: Vibrato::new(NEY_VIBRATO_CENTS),
                    breath_envelope: pluck(
                        time,
                        NEY_BREATH_LEVEL * velocity,
                        NEY_BREATH_ATTACK,
                        NEY_BREATH_SECONDS / 3.0,
                    ),
                    breath_filter: Biquad::new(
                        FilterKind::Bandpass,
                        f64::from(NEY_BREATH_FREQUENCY),
                        NEY_BREATH_Q,
                        sample_rate,
                    ),
                    breath: NoiseBurst::new(noise_offset, NEY_BREATH_SECONDS, sample_rate),
                };
                let stop = end + NEY_RELEASE + HELD_NOTE_TAIL;
                Self::new(Sound::Ney(ney), time, stop, 1.0)
            }
            Instrument::Horn => {
                let mut cutoff = Param::new(0.0);
                cutoff
                    .set_at((frequency * HORN_CLOSED) as f32, time)
                    .linear_to((frequency * HORN_OPEN) as f32, time + HORN_ATTACK)
                    .target_at(
                        (frequency * HORN_SUSTAIN) as f32,
                        time + HORN_ATTACK,
                        HORN_CLOSING,
                    );
                let horn = Horn {
                    frequency,
                    envelope: held(time, end, HORN_LEVEL * velocity, HORN_ATTACK, HORN_RELEASE),
                    cutoff,
                    filter: Biquad::new(
                        FilterKind::Lowpass,
                        frequency * HORN_CLOSED,
                        HORN_FILTER_Q,
                        sample_rate,
                    ),
                    bell: Oscillator::new(Wave::Sawtooth),
                    reed: Oscillator::new(Wave::Square),
                    vibrato: Vibrato::new(HORN_VIBRATO_CENTS),
                };
                let stop = end + HORN_RELEASE + HELD_NOTE_TAIL;
                Self::new(Sound::Horn(horn), time, stop, 1.0)
            }
        }
    }

    /// A stroke of the frame drum.
    pub fn drum(
        drum: Drum,
        time: f64,
        velocity: f32,
        sample_rate: f64,
        noise_offset: usize,
    ) -> Self {
        match drum {
            Drum::Dum => {
                let mut pitch = Param::new(DUM_FROM_HZ);
                pitch
                    .set_at(DUM_FROM_HZ, time)
                    .exponential_to(DUM_TO_HZ, time + DUM_PITCH_DROP);
                let thump_stop = time + DUM_DECAY * DUM_LENGTH_IN_DECAYS;
                let dum = Dum {
                    envelope: pluck(time, DUM_LEVEL * velocity, DUM_ATTACK, DUM_DECAY),
                    pitch,
                    thump: Oscillator::new(Wave::Sine),
                    thump_stop,
                    slap_envelope: pluck(
                        time,
                        DUM_SLAP_LEVEL * velocity,
                        DUM_SLAP_ATTACK,
                        DUM_SLAP_DECAY,
                    ),
                    slap_filter: Biquad::new(
                        FilterKind::Lowpass,
                        f64::from(DUM_SLAP_CUTOFF),
                        DUM_SLAP_Q,
                        sample_rate,
                    ),
                    slap: NoiseBurst::new(noise_offset, DUM_SLAP_SECONDS, sample_rate),
                };
                Self::new(Sound::Dum(dum), time, thump_stop, 1.0)
            }
            Drum::Tak => {
                let click_seconds = TAK_DECAY * TAK_LENGTH_IN_DECAYS;
                let ring_stop = time + TAK_RING_SECONDS;
                let tak = Tak {
                    envelope: pluck(time, TAK_LEVEL * velocity, TAK_ATTACK, TAK_DECAY),
                    filter: Biquad::new(
                        FilterKind::Bandpass,
                        f64::from(TAK_FREQUENCY),
                        TAK_Q,
                        sample_rate,
                    ),
                    click: NoiseBurst::new(noise_offset, click_seconds, sample_rate),
                    ring_envelope: pluck(
                        time,
                        TAK_RING_LEVEL * velocity,
                        TAK_ATTACK,
                        TAK_RING_DECAY,
                    ),
                    ring: Oscillator::new(Wave::Triangle),
                    ring_stop,
                };
                Self::new(
                    Sound::Tak(tak),
                    time,
                    ring_stop.max(time + click_seconds),
                    1.0,
                )
            }
        }
    }

    /// A drone on `root` (MIDI) from `time` on, fading in; until it is stopped.
    pub fn drone(time: f64, root: i32, dark: bool, sample_rate: f64) -> Self {
        let mut level = Param::new(0.0);
        level
            .set_at(0.0, time)
            .linear_to(DRONE_LEVEL, time + DRONE_FADE_IN);
        let cutoff = if dark {
            DARK_DRONE_CUTOFF
        } else {
            DRONE_CUTOFF
        };
        let mut frequencies = [0.0; MOST_DRONE_TONES];
        let mut count = 0;
        let dark_interval = dark.then_some(DARK_DRONE_INTERVAL);
        for (index, interval) in DRONE_INTERVALS.into_iter().chain(dark_interval).enumerate() {
            let pitch = frequency(f64::from(root) + interval);
            frequencies[index] = detuned(pitch, f64::from(drone_detune(index)));
            count += 1;
        }
        let drone = Drone {
            level,
            filter: Biquad::new(
                FilterKind::Lowpass,
                f64::from(cutoff),
                DRONE_FILTER_Q,
                sample_rate,
            ),
            frequencies,
            tones: [Oscillator::new(Wave::Sawtooth); MOST_DRONE_TONES],
            count,
            swell: dark.then_some(Oscillator::new(Wave::Sine)),
        };
        Self::new(Sound::Drone(drone), time, f64::INFINITY, 1.0)
    }

    /// A recording at `volume` and playback `rate`, from `time` on.
    pub fn recording(
        sample: Sample,
        recordings: &Recordings,
        time: f64,
        volume: f32,
        rate: f32,
        sample_rate: f64,
    ) -> Self {
        let recording = recordings.get(sample);
        let playhead = Playhead::new(sample, recording, rate, sample_rate);
        let end = time + playhead.seconds(recording, sample_rate);
        Self::new(Sound::Recording(playhead), time, end, volume)
    }

    /// A footstep: the softened click, and the low body under it.
    pub fn footstep(
        sample: Sample,
        recordings: &Recordings,
        time: f64,
        rate: f32,
        sample_rate: f64,
    ) -> Self {
        let recording = recordings.get(sample);
        let body = Playhead::new(sample, recording, rate * FOOTSTEP_BODY_RATE, sample_rate);
        // The low filter rings on a little after the body.
        let end = time + body.seconds(recording, sample_rate) + 0.05;
        let footstep = Footstep {
            click: Playhead::new(sample, recording, rate, sample_rate),
            click_filter: Biquad::new(
                FilterKind::Lowpass,
                f64::from(FOOTSTEP_CUTOFF),
                FOOTSTEP_Q,
                sample_rate,
            ),
            body,
            body_filter: Biquad::new(
                FilterKind::Lowpass,
                f64::from(FOOTSTEP_BODY_CUTOFF),
                FOOTSTEP_BODY_Q,
                sample_rate,
            ),
        };
        Self::new(Sound::Footstep(footstep), time, end, FOOTSTEP_VOLUME)
    }

    /// The purring loop, from `offset` seconds into the recording, fading in to `volume`.
    pub fn purr(
        recordings: &Recordings,
        now: f64,
        offset: f64,
        volume: f32,
        sample_rate: f64,
    ) -> Self {
        let recording = recordings.get(Sample::PurrLoop);
        let mut playhead = Playhead::new(Sample::PurrLoop, recording, 1.0, sample_rate);
        let looping = recording.purr_loop();
        playhead.looping = Some(looping);
        playhead.position = (offset * f64::from(recording.sample_rate)).min(looping.1);
        let mut level = Param::new(0.0);
        level.ramp_to(volume, now, PURR_FADE_IN);
        let purr = Purr { playhead, level };
        Self::new(Sound::Purr(purr), now, f64::INFINITY, 1.0)
    }

    /// Fades the purr to `volume`, or out and stops it.
    pub fn fade_purr(&mut self, volume: Option<f32>, now: f64) {
        if let Sound::Purr(purr) = &mut self.sound {
            match volume {
                Some(volume) => purr.level.ramp_to(volume, now, PURR_FADE),
                None => {
                    purr.level.ramp_to(0.0, now, PURR_FADE);
                    self.end = now + PURR_FADE + PURR_STOP_MARGIN;
                }
            }
        }
    }

    /// Fades the drone out from `time` on (or from `now`, if that's later).
    pub fn stop_drone(&mut self, now: f64, time: f64) {
        if let Sound::Drone(drone) = &mut self.sound {
            let start = time.max(now);
            if start > now {
                drone
                    .level
                    .cancel_from(start)
                    .target_at(0.0, start, DRONE_FADE_OUT / 4.0);
            } else {
                drone.level.ramp_to(0.0, now, DRONE_FADE_OUT);
            }
            self.end = self.end.min(start + DRONE_FADE_OUT + DRONE_STOP_MARGIN);
        }
    }

    /// The next sample at `time` (the sound has started).
    pub fn next(&mut self, time: f64, context: &Context) -> f32 {
        let rate = context.sample_rate;
        let retune = self.tick.is_multiple_of(RETUNE_EVERY);
        self.tick = self.tick.wrapping_add(1);
        let value = match &mut self.sound {
            Sound::Oud(oud) => {
                let envelope = oud.envelope.at(time);
                let cutoff = oud.cutoff.at(time);
                if retune {
                    oud.filter.set_frequency(f64::from(cutoff), rate);
                }
                let [first, second] = &mut oud.strings;
                let strings = first.next(oud.frequency, rate)
                    + second.next(
                        detuned(oud.frequency, f64::from(OUD_SECOND_STRING_CENTS)),
                        rate,
                    );
                oud.filter.process(strings) * envelope
            }
            Sound::Ney(ney) => {
                let envelope = ney.envelope.at(time);
                let frequency = detuned(ney.frequency, ney.vibrato.next(rate));
                let tone = ney.tone.next(frequency, rate)
                    + ney.overtone.next(frequency * 2.0, rate) * NEY_OVERTONE_LEVEL;
                let breath = ney.breath_filter.process(ney.breath.next(context.noise));
                ney.filter.process(tone) * envelope + breath * ney.breath_envelope.at(time)
            }
            Sound::Horn(horn) => {
                let envelope = horn.envelope.at(time);
                let cutoff = horn.cutoff.at(time);
                if retune {
                    horn.filter.set_frequency(f64::from(cutoff), rate);
                }
                let frequency = detuned(horn.frequency, horn.vibrato.next(rate));
                let reed = detuned(frequency, f64::from(HORN_REED_CENTS));
                let tone =
                    horn.bell.next(frequency, rate) + horn.reed.next(reed, rate) * HORN_REED_LEVEL;
                horn.filter.process(tone) * envelope
            }
            Sound::Dum(dum) => {
                let thump = if time < dum.thump_stop {
                    let pitch = f64::from(dum.pitch.at(time));
                    dum.thump.next(pitch, rate) * dum.envelope.at(time)
                } else {
                    0.0
                };
                let slap = dum.slap_filter.process(dum.slap.next(context.noise));
                thump + slap * dum.slap_envelope.at(time)
            }
            Sound::Tak(tak) => {
                let click = tak.filter.process(tak.click.next(context.noise));
                let ring = if time < tak.ring_stop {
                    tak.ring.next(TAK_RING_HZ, rate) * tak.ring_envelope.at(time)
                } else {
                    0.0
                };
                click * tak.envelope.at(time) + ring
            }
            Sound::Drone(drone) => {
                let mut tones = 0.0;
                for index in 0..drone.count {
                    tones += drone.tones[index].next(drone.frequencies[index], rate);
                }
                // As in the browser, the swell is added to the level, which it may push below zero.
                let swell = drone.swell.as_mut().map_or(0.0, |swell| {
                    swell.next(DARK_SWELL_RATE, rate) * DARK_SWELL_DEPTH
                });
                drone.filter.process(tones) * (drone.level.at(time) + swell)
            }
            Sound::Recording(playhead) => playhead.next(context.recordings),
            Sound::Footstep(footstep) => {
                let click = footstep
                    .click_filter
                    .process(footstep.click.next(context.recordings));
                let body = footstep
                    .body_filter
                    .process(footstep.body.next(context.recordings));
                click + body * FOOTSTEP_BODY_VOLUME
            }
            Sound::Purr(purr) => purr.playhead.next(context.recordings) * purr.level.at(time),
        };
        value * self.volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    fn context<'a>(noise: &'a Noise, recordings: &'a Recordings) -> Context<'a> {
        Context {
            sample_rate: RATE,
            noise,
            recordings,
        }
    }

    /// Plays `playing` from its start to its end (at most `longest` seconds).
    fn play(mut playing: Playing, longest: f64) -> Vec<f32> {
        let noise = Noise::new(1.0, RATE);
        let recordings = Recordings::decode_all();
        let context = context(&noise, &recordings);
        let length = ((playing.end - playing.start).min(longest) * RATE) as usize;
        (0..length)
            .map(|index| playing.next(playing.start + index as f64 / RATE, &context))
            .collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    /// The fundamental frequency of `samples`, from the first strong peak of their
    /// autocorrelation (zero crossings would count the overtones, too).
    fn fundamental(samples: &[f32]) -> f64 {
        let correlation = |lag: usize| -> f64 {
            samples
                .iter()
                .zip(&samples[lag..])
                .map(|(a, b)| f64::from(*a) * f64::from(*b))
                .sum()
        };
        let lags = (RATE / 1000.0) as usize..(RATE / 50.0) as usize;
        let correlations: Vec<(usize, f64)> = lags.map(|lag| (lag, correlation(lag))).collect();
        let strongest = correlations
            .iter()
            .fold(0.0_f64, |strongest, &(_, value)| strongest.max(value));
        // The first local maximum that is nearly as strong as the strongest.
        let lag = correlations
            .windows(3)
            .find(|window| {
                window[1].1 >= 0.9 * strongest
                    && window[1].1 >= window[0].1
                    && window[1].1 >= window[2].1
            })
            .map_or(1, |window| window[1].0);
        RATE / lag as f64
    }

    #[test]
    fn a_plucked_note_rings_at_its_pitch_and_dies_away() {
        let note = Playing::note(Instrument::Oud, 1.0, 57, 1.0, 1.0, RATE, 0);
        assert!((note.end - 2.24).abs() < 1e-9, "damped after the note");
        let samples = play(note, 10.0);
        // A3 is 220 Hz (a period of 218.2 samples).
        let pitch = fundamental(&samples[4800..9600]);
        assert!((pitch - 220.0).abs() < 1.5, "{pitch} Hz");
        assert!(peak(&samples) > 0.1 && peak(&samples) < 1.0);
        let tail = peak(&samples[samples.len() - 480..]);
        assert!(tail < 1e-3, "silent at the end: {tail}");
    }

    #[test]
    fn held_notes_last_as_long_as_they_are_held() {
        for instrument in [Instrument::Ney, Instrument::Horn] {
            let note = Playing::note(instrument, 0.0, 69, 0.5, 0.8, RATE, 100);
            let samples = play(note, 10.0);
            let held = peak(&samples[12_000..24_000]);
            assert!(held > 0.05, "{instrument:?} sounds while held: {held}");
            let tail = peak(&samples[samples.len() - 48..]);
            assert!(
                tail < 0.01,
                "{instrument:?} is silent after its release: {tail}"
            );
            let pitch = fundamental(&samples[4800..9600]);
            assert!(
                (pitch - 440.0).abs() < 6.0,
                "{instrument:?} plays A4: {pitch} Hz"
            );
        }
    }

    #[test]
    fn the_drum_strokes_are_short() {
        for drum in [Drum::Dum, Drum::Tak] {
            let stroke = Playing::drum(drum, 0.0, 1.0, RATE, 5000);
            assert!(stroke.end < 0.6);
            let samples = play(stroke, 1.0);
            assert!(peak(&samples) > 0.05, "{drum:?}");
            assert!(peak(&samples[samples.len() - 240..]) < 0.01, "{drum:?}");
        }
    }

    #[test]
    fn the_drone_swells_and_fades_when_stopped() {
        let mut drone = Playing::drone(0.0, 45, false, RATE);
        assert_eq!(drone.end, f64::INFINITY);
        drone.stop_drone(1.0, 3.0);
        assert!((drone.end - (3.0 + DRONE_FADE_OUT + DRONE_STOP_MARGIN)).abs() < 1e-9);
        let samples = play(drone, 10.0);
        let quiet = peak(&samples[..4800]);
        let full = peak(&samples[(2.0 * RATE) as usize..(2.5 * RATE) as usize]);
        assert!(quiet < full, "fades in: {quiet} < {full}");
        assert!(
            peak(&samples[samples.len() - 480..]) < full * 0.1,
            "faded out"
        );

        let mut dark = Playing::drone(0.0, 44, true, RATE);
        dark.stop_drone(5.0, 1.0);
        assert!((dark.end - (5.0 + DRONE_FADE_OUT + DRONE_STOP_MARGIN)).abs() < 1e-9);
        let Sound::Drone(drone) = dark.sound else {
            panic!("a drone");
        };
        assert_eq!(drone.count, 4, "with the octave below");
    }

    #[test]
    fn recordings_play_at_their_rate() {
        let recordings = Recordings::decode_all();
        let normal = Playing::recording(Sample::Meow1, &recordings, 0.0, 0.7, 1.0, RATE);
        let fast = Playing::recording(Sample::Meow1, &recordings, 0.0, 0.7, 2.0, RATE);
        let length = recordings.get(Sample::Meow1).seconds();
        assert!((normal.end - length).abs() < 1e-6);
        assert!((fast.end - length / 2.0).abs() < 1e-6);
        let samples = play(normal, 10.0);
        assert!(peak(&samples) > 0.1 && peak(&samples) <= 0.7);
        let step = Playing::footstep(Sample::StepWood1, &recordings, 0.0, 1.0, RATE);
        assert!(peak(&play(step, 1.0)) > 0.02);
    }

    #[test]
    fn the_purr_loops_until_it_is_stopped() {
        let recordings = Recordings::decode_all();
        let mut purr = Playing::purr(&recordings, 0.0, 10.0, 0.5, RATE);
        assert_eq!(purr.end, f64::INFINITY);
        let noise = Noise::new(1.0, RATE);
        let context = context(&noise, &recordings);
        // Past the loop's end, it carries on from its start.
        let samples: Vec<f32> = (0..(2.0 * RATE) as usize)
            .map(|index| purr.next(index as f64 / RATE, &context))
            .collect();
        assert!(peak(&samples[RATE as usize..]) > 0.05);
        purr.fade_purr(Some(0.25), 2.0);
        purr.fade_purr(None, 2.5);
        assert!((purr.end - (2.5 + PURR_FADE + PURR_STOP_MARGIN)).abs() < 1e-9);
    }
}
