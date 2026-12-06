//! Playing without a sound card: the same director and synthesiser as
//! [`crate::NativeAudio`], but the frames are collected instead of played, to
//! check them in tests or to listen to them as a WAV file.

use std::io::{self, Write};
use std::sync::Arc;

use rtrb::RingBuffer;

use crate::director::Director;
use crate::recordings::Recordings;
use crate::synth::{Clock, Synth};

/// Room in the queue between the director and the synthesiser.
pub const QUEUE_CAPACITY: usize = 4096;

/// A director and its synthesiser, rendering into memory.
pub struct Offline {
    pub director: Director,
    synth: Synth,
    sample_rate: u32,
}

impl Offline {
    /// Music and effects on, at `sample_rate`; `recordings` decoded once and shared.
    pub fn new(sample_rate: u32, recordings: Arc<Recordings>) -> Self {
        let clock = Arc::new(Clock::new(sample_rate));
        let (producer, consumer) = RingBuffer::new(QUEUE_CAPACITY);
        Self {
            director: Director::new(producer, Arc::clone(&clock), true, true, 1),
            synth: Synth::new(clock, consumer, recordings),
            sample_rate,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Renders `seconds` and appends the frames (left, right) to `out`.
    pub fn render(&mut self, seconds: f64, out: &mut Vec<[f32; 2]>) {
        let frames = (seconds * f64::from(self.sample_rate)).round() as usize;
        self.synth.render(frames, |frame| out.push(frame));
    }

    /// How many sounds are playing or waiting.
    pub fn voices(&self) -> usize {
        self.synth.voices()
    }
}

/// Writes `frames` as a 16-bit stereo WAV file.
pub fn write_wav(out: &mut impl Write, frames: &[[f32; 2]], sample_rate: u32) -> io::Result<()> {
    const CHANNELS: u16 = 2;
    const BYTES_PER_SAMPLE: u16 = 2;
    let data_length = u32::try_from(frames.len() * usize::from(CHANNELS * BYTES_PER_SAMPLE))
        .map_err(|_| io::Error::other("too long for a WAV file"))?;
    let block_align = CHANNELS * BYTES_PER_SAMPLE;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + data_length).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16_u32.to_le_bytes())?;
    out.write_all(&1_u16.to_le_bytes())?; // PCM
    out.write_all(&CHANNELS.to_le_bytes())?;
    out.write_all(&sample_rate.to_le_bytes())?;
    out.write_all(&(sample_rate * u32::from(block_align)).to_le_bytes())?;
    out.write_all(&block_align.to_le_bytes())?;
    out.write_all(&(BYTES_PER_SAMPLE * 8).to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&data_length.to_le_bytes())?;
    for frame in frames {
        for side in frame {
            let sample = (side.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
            out.write_all(&sample.to_le_bytes())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wav_file_has_its_header_and_samples() {
        let mut file = Vec::new();
        write_wav(&mut file, &[[0.0, 1.0], [-1.0, 0.5]], 44_100).expect("written");
        assert_eq!(file.len(), 44 + 8);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(&file[8..16], b"WAVEfmt ");
        assert_eq!(
            u32::from_le_bytes([file[24], file[25], file[26], file[27]]),
            44_100
        );
        assert_eq!(&file[36..40], b"data");
        assert_eq!(i16::from_le_bytes([file[46], file[47]]), i16::MAX);
        assert_eq!(i16::from_le_bytes([file[48], file[49]]), -i16::MAX);
    }
}
