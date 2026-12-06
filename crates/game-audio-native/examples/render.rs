//! Renders a short excerpt of the native sound to a WAV file, without a sound
//! card: the day's music with footsteps, the ladder, a meow and the purr; the
//! change to *Aida* at sunset; the fanfare as the wall is finished. Prints the
//! level of every two seconds and what started when.
//!
//! ```text
//! cargo run --release --package game-audio-native --example render -- [excerpt.wav]
//! ```

use std::fs::File;
use std::io::BufWriter;
use std::sync::Arc;

use game_audio::{Cue, Section};
use game_audio_native::{Offline, Recordings, Situation, write_wav};

const RATE: u32 = 48_000;
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SUNSET: f64 = 12.0;
const WALL_FINISHED: f64 = 30.0;
const LENGTH: f64 = 36.0;

/// The cues of the excerpt, at their times.
fn cues_at(time: f64) -> Vec<Cue> {
    let at = |moment: f64| (time - moment).abs() < FRAME_SECONDS / 2.0;
    let mut cues = Vec::new();
    if at(2.0) {
        cues.push(Cue::Meow);
    }
    // Walking for two seconds: a step every 0.24 s.
    for step in 0..9 {
        if at(3.0 + 0.24 * f64::from(step)) {
            cues.push(Cue::Footstep);
        }
    }
    if at(5.5) {
        cues.push(Cue::LadderKnock);
    }
    if at(6.0) || at(6.4) || at(6.8) {
        cues.push(Cue::LadderCreak);
    }
    if at(7.5) {
        cues.push(Cue::LadderSetDown);
    }
    if at(WALL_FINISHED) {
        cues.push(Cue::Victory);
    }
    cues
}

fn situation_at(time: f64) -> Situation {
    Situation {
        paused: false,
        over: time >= WALL_FINISHED,
        section: if time >= SUNSET {
            Section::Dusk
        } else {
            Section::Day
        },
        // Carrying the cat, then petting it.
        purr: match time {
            8.0..9.5 => 0.6,
            9.5..11.0 => 1.0,
            _ => 0.0,
        },
    }
}

fn decibels(level: f64) -> f64 {
    20.0 * level.max(1e-12).log10()
}

fn main() -> std::io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "excerpt.wav".into());
    let mut offline = Offline::new(RATE, Arc::new(Recordings::decode_all()));
    let mut frames = Vec::new();
    let started = std::time::Instant::now();
    let mut time = 0.0;
    while time < LENGTH {
        let cues = cues_at(time);
        offline.director.play_cues(&cues);
        offline.director.update_to(situation_at(time));
        for entry in offline.director.take_log() {
            println!("{time:6.2} s  {entry}");
        }
        offline.render(FRAME_SECONDS, &mut frames);
        time += FRAME_SECONDS;
    }

    let elapsed = started.elapsed().as_secs_f64();
    println!(
        "\nRendered {LENGTH} s in {elapsed:.2} s ({:.0} × real time)",
        LENGTH / elapsed
    );
    println!("\n  from     RMS      peak");
    let mut worst = 0.0_f32;
    for (index, chunk) in frames.chunks(2 * RATE as usize).enumerate() {
        let samples = chunk.iter().flatten();
        let sum: f64 = samples.clone().map(|&s| f64::from(s).powi(2)).sum();
        let rms = (sum / (chunk.len() * 2) as f64).sqrt();
        let peak = samples.fold(0.0_f32, |peak, s| peak.max(s.abs()));
        worst = worst.max(peak);
        println!(
            "{:4} s  {:6.1} dB  {:6.1} dB",
            index * 2,
            decibels(rms),
            decibels(f64::from(peak))
        );
    }
    let finite = frames.iter().flatten().all(|sample| sample.is_finite());
    println!(
        "\nPeak {:.1} dBFS; all samples finite: {finite}",
        decibels(f64::from(worst))
    );
    write_wav(&mut BufWriter::new(File::create(&path)?), &frames, RATE)?;
    println!("Written to {path}");
    Ok(())
}
