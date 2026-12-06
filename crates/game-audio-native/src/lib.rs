//! Native sound of Anubis MUST Paint the Wall: the same music and effects as
//! in the browser, without one.
//!
//! What plays and when is decided by `game-audio`, as for the browser. Here,
//! a [`Director`] on the game's thread turns those decisions into commands,
//! and a software [`Synth`] in the audio callback plays them: the instruments
//! of the Web Audio version, rebuilt from the same oscillators, envelopes and
//! filters ([`voices`]), the recordings decoded from the MP3 files
//! ([`recordings`]), and the mix with its reverb and compressor ([`master`]).
//! The two only share a lock-free queue and an atomic clock, so the callback
//! never waits for the game, allocates or locks.
//!
//! The sound goes out through [`cpal`] (on Linux, ALSA). The melodies and
//! recordings are built into the program, so nothing has to be installed
//! beside it. [`Offline`] renders the same sound into memory, for the tests and
//! for listening to it as a WAV file (`examples/render.rs`).
//!
//! ```no_run
//! # let mut game = game_core::Game::new(1);
//! # let input = game_core::Input::default();
//! let mut audio = game_audio_native::NativeAudio::new(); // `None` without a sound card
//! // Every step of the game:
//! let events = game.update(1.0 / 60.0, &input).to_vec();
//! if let Some(audio) = &mut audio {
//!     audio.on_events(&events, &game);
//!     audio.update(&game);
//! }
//! ```

pub mod director;
pub mod dsp;
pub mod master;
pub mod offline;
pub mod param;
pub mod recordings;
pub mod synth;
pub mod voices;

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use game_audio::{Piece, Section};
use game_core::{Event, Game};
use rtrb::RingBuffer;

pub use director::{Director, Situation};
pub use offline::{Offline, write_wav};
pub use recordings::Recordings;
pub use synth::{Clock, Command, Synth};

/// The sound, playing on the default output device.
pub struct NativeAudio {
    director: Director,
    /// Plays as long as it is kept.
    _stream: Stream,
}

impl NativeAudio {
    /// Starts the sound with music and effects on; `None` if there is no sound card
    /// (the game then stays silent).
    pub fn new() -> Option<Self> {
        Self::with_switches(true, true)
    }

    /// Starts the sound with the switches as saved (see `game_audio::switches`).
    pub fn with_switches(music: bool, effects: bool) -> Option<Self> {
        let device = cpal::default_host().default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let format = supported.sample_format();
        let config = supported.config();
        let clock = Arc::new(Clock::new(config.sample_rate));
        let (producer, consumer) = RingBuffer::new(offline::QUEUE_CAPACITY);
        let synth = Synth::new(
            Arc::clone(&clock),
            consumer,
            Arc::new(Recordings::decode_all()),
        );
        let stream = match format {
            SampleFormat::F32 => output::<f32>(&device, config, synth),
            SampleFormat::F64 => output::<f64>(&device, config, synth),
            SampleFormat::I16 => output::<i16>(&device, config, synth),
            SampleFormat::U16 => output::<u16>(&device, config, synth),
            SampleFormat::I32 => output::<i32>(&device, config, synth),
            SampleFormat::U32 => output::<u32>(&device, config, synth),
            SampleFormat::I8 => output::<i8>(&device, config, synth),
            SampleFormat::U8 => output::<u8>(&device, config, synth),
            _ => None,
        }?;
        stream.play().ok()?;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |time| time.as_nanos() as u64);
        Some(Self {
            director: Director::new(producer, clock, music, effects, seed),
            _stream: stream,
        })
    }

    /// Plays the effects of one step of the game, with its `events`.
    pub fn on_events(&mut self, events: &[Event], game: &Game) {
        self.director.on_events(events, game);
    }

    /// Keeps the music and the purr going, follows the time of day, and is silent
    /// while the game is paused; once per frame.
    pub fn update(&mut self, game: &Game) {
        self.director.update(game);
    }

    pub fn music(&self) -> bool {
        self.director.music()
    }

    pub fn effects(&self) -> bool {
        self.director.effects()
    }

    /// Switches the music on or off; it fades.
    pub fn set_music(&mut self, on: bool) {
        self.director.set_music(on);
    }

    /// Switches the sound effects on or off; they fade.
    pub fn set_effects(&mut self, on: bool) {
        self.director.set_effects(on);
    }

    /// No sound while the window is hidden (e.g. minimised); it continues where it was.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.director.set_hidden(hidden);
    }

    /// The melody playing (or the last one), e.g. to show its title.
    pub fn piece(&self) -> Option<Piece> {
        self.director.piece()
    }

    /// The section of the music playing, if any.
    pub fn section(&self) -> Option<Section> {
        self.director.section()
    }
}

/// An output stream on `device` that plays `synth`, in samples of type `T`:
/// the left and right side on the first two channels, their mean on any others.
fn output<T>(device: &cpal::Device, config: StreamConfig, mut synth: Synth) -> Option<Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                let mut frames = data.chunks_exact_mut(channels);
                synth.render(frames.len(), |sides| {
                    if let Some(frame) = frames.next() {
                        fill_frame(frame, sides);
                    }
                });
            },
            // A lost device or an underrun: the game carries on without sound.
            |_| {},
            None,
        )
        .ok()
}

/// Writes a frame to the channels of `frame`: a mono device gets the mean of the
/// sides, stereo both, and any further channels the mean again.
fn fill_frame<T: cpal::Sample + FromSample<f32>>(frame: &mut [T], [left, right]: [f32; 2]) {
    let mean = (left + right) * 0.5;
    let stereo = frame.len() >= 2;
    for (index, sample) in frame.iter_mut().enumerate() {
        let value = match index {
            0 if stereo => left,
            1 => right,
            _ => mean,
        };
        *sample = T::from_sample(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_fill_every_channel() {
        let mut mono = [0.0_f32];
        fill_frame(&mut mono, [0.2, 0.4]);
        assert!((mono[0] - 0.3).abs() < 1e-6);
        let mut surround = [0_i16; 4];
        fill_frame(&mut surround, [1.0, -1.0]);
        assert_eq!(surround, [i16::MAX, i16::MIN, 0, 0]);
    }
}
