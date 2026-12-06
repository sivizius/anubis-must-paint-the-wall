//! The recordings in `assets/audio/`, built into the program and decoded once
//! at the start, with Symphonia's MP3 decoder: mono, at their own sample rate
//! (44.1 kHz); the synthesiser resamples them as it plays them.

use std::io::Cursor;

use game_audio::samples::{PURR_LOOP_SECONDS, Sample, purr_loop_start};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// A decoded recording.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    /// Mono samples, from -1 to 1.
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl Recording {
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.sample_rate.max(1))
    }

    /// Where the purr's loop starts and ends, in samples: after the encoder's
    /// delay, if the decoder left it in (see `assets/audio/README.md`).
    pub fn purr_loop(&self) -> (f64, f64) {
        let rate = f64::from(self.sample_rate);
        let start = purr_loop_start(self.seconds()) * rate;
        let end = (start + PURR_LOOP_SECONDS * rate).min(self.samples.len() as f64);
        (start, end)
    }
}

/// Every recording, by [`Sample::index`]; a file that can't be decoded stays empty (silent).
#[derive(Clone, Debug, Default)]
pub struct Recordings {
    recordings: Vec<Recording>,
}

impl Recordings {
    /// Decodes every recording built into the program.
    pub fn decode_all() -> Self {
        Self {
            recordings: Sample::ALL
                .iter()
                .map(|&sample| decode_mp3(mp3_of(sample)).unwrap_or_default())
                .collect(),
        }
    }

    pub fn get(&self, sample: Sample) -> &Recording {
        &self.recordings[sample.index()]
    }

    /// How many recordings could be decoded.
    pub fn decoded(&self) -> usize {
        self.recordings
            .iter()
            .filter(|recording| !recording.samples.is_empty())
            .count()
    }
}

/// The file of a recording, built into the program.
pub fn mp3_of(sample: Sample) -> &'static [u8] {
    macro_rules! audio {
        ($name:literal) => {
            include_bytes!(concat!("../../../assets/audio/", $name, ".mp3"))
        };
    }
    match sample {
        Sample::Meow1 => audio!("meow-1"),
        Sample::Meow2 => audio!("meow-2"),
        Sample::Meow3 => audio!("meow-3"),
        Sample::Meow4 => audio!("meow-4"),
        Sample::Meow5 => audio!("meow-5"),
        Sample::Meow6 => audio!("meow-6"),
        Sample::PurrLoop => audio!("purr-loop"),
        Sample::StepWood1 => audio!("step-wood-1"),
        Sample::StepWood2 => audio!("step-wood-2"),
        Sample::StepWood3 => audio!("step-wood-3"),
        Sample::StepWood4 => audio!("step-wood-4"),
        Sample::StepWood5 => audio!("step-wood-5"),
        Sample::LadderCreak1 => audio!("ladder-creak-1"),
        Sample::LadderCreak2 => audio!("ladder-creak-2"),
        Sample::LadderCreak3 => audio!("ladder-creak-3"),
        Sample::LadderKnock1 => audio!("ladder-knock-1"),
        Sample::LadderKnock2 => audio!("ladder-knock-2"),
        Sample::LadderSetDown => audio!("ladder-set-down"),
    }
}

/// Decodes an MP3 file, mixed down to mono; `None` if it isn't one.
pub fn decode_mp3(bytes: &'static [u8]) -> Option<Recording> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .ok()?;
    let track = format.default_track(TrackType::Audio)?;
    let track_id = track.id;
    let parameters = track.codec_params.as_ref()?.audio()?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(parameters, &AudioDecoderOptions::default())
        .ok()?;
    let mut recording = Recording::default();
    let mut interleaved: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(_) => return None,
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buffer) => {
                let channels = buffer.spec().channels().count().max(1);
                recording.sample_rate = buffer.spec().rate();
                interleaved.resize(buffer.samples_interleaved(), 0.0);
                buffer.copy_to_slice_interleaved(&mut interleaved);
                recording.samples.extend(
                    interleaved
                        .chunks_exact(channels)
                        .map(|frame| frame.iter().sum::<f32>() / channels as f32),
                );
            }
            // A damaged frame is skipped, as browsers do.
            Err(Error::DecodeError(_)) => {}
            Err(_) => return None,
        }
    }
    (recording.sample_rate > 0 && !recording.samples.is_empty()).then_some(recording)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recording_decodes_to_mono_at_44_1_khz() {
        let recordings = Recordings::decode_all();
        assert_eq!(recordings.decoded(), Sample::ALL.len());
        for sample in Sample::ALL {
            let recording = recordings.get(sample);
            assert_eq!(recording.sample_rate, 44_100, "{}", sample.name());
            let peak = recording
                .samples
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
            // Normalised to a peak of at most −1 dBFS (0.89), see the README.
            assert!(peak > 0.05 && peak < 0.95, "{}: {peak}", sample.name());
            assert!(recording.samples.iter().all(|sample| sample.is_finite()));
        }
        let meow = recordings.get(Sample::Meow1).seconds();
        assert!((meow - 1.0).abs() < 0.05, "meow-1 lasts 1 s: {meow}");
    }

    #[test]
    fn the_purr_loops_over_exactly_its_length() {
        let recordings = Recordings::decode_all();
        let purr = recordings.get(Sample::PurrLoop);
        let (start, end) = purr.purr_loop();
        assert!((end - start - 459_264.0).abs() < 1.0, "{start}–{end}");
        assert!(start == 0.0 || (start - 1105.0).abs() < 1.0, "{start}");
        assert!(end <= purr.samples.len() as f64);
    }

    #[test]
    fn anything_else_is_not_decoded() {
        assert_eq!(decode_mp3(b"not an mp3 file at all"), None);
        assert_eq!(decode_mp3(b""), None);
    }
}
