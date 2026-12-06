//! Listening without ears: the native sound rendered offline, as the game
//! drives it, and checked by numbers (levels, clipping, the change at sunset).

use std::sync::{Arc, OnceLock};

use game_audio::{Cue, Section};
use game_audio_native::{Offline, Recordings, Situation};

const RATE: u32 = 48_000;
/// The game updates the sound once per frame.
const FRAME_SECONDS: f64 = 1.0 / 60.0;

fn recordings() -> Arc<Recordings> {
    static RECORDINGS: OnceLock<Arc<Recordings>> = OnceLock::new();
    Arc::clone(RECORDINGS.get_or_init(|| Arc::new(Recordings::decode_all())))
}

fn situation(section: Section) -> Situation {
    Situation {
        paused: false,
        over: false,
        section,
        purr: 0.0,
    }
}

/// Plays `seconds` in `situation`, frame by frame, and returns the frames.
fn play(offline: &mut Offline, situation: Situation, seconds: f64) -> Vec<[f32; 2]> {
    let mut frames = Vec::new();
    let mut time = 0.0;
    while time < seconds - 1e-9 {
        offline.director.update_to(situation);
        offline.render(FRAME_SECONDS, &mut frames);
        time += FRAME_SECONDS;
    }
    frames
}

fn peak(frames: &[[f32; 2]]) -> f32 {
    frames
        .iter()
        .flatten()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn rms(frames: &[[f32; 2]]) -> f64 {
    let sum: f64 = frames.iter().flatten().map(|&s| f64::from(s).powi(2)).sum();
    (sum / (frames.len() * 2).max(1) as f64).sqrt()
}

fn decibels(level: f64) -> f64 {
    20.0 * level.max(1e-12).log10()
}

/// Every frame is a number and within full scale.
fn assert_clean(frames: &[[f32; 2]]) {
    assert!(frames.iter().flatten().all(|sample| sample.is_finite()));
    assert!(peak(frames) < 1.0, "clipped: {}", peak(frames));
}

#[test]
fn the_day_music_plays_at_a_sensible_level() {
    let mut offline = Offline::new(RATE, recordings());
    let frames = play(&mut offline, situation(Section::Day), 8.0);
    assert_clean(&frames);
    let level = decibels(rms(&frames[RATE as usize..]));
    assert!((-40.0..-10.0).contains(&level), "{level:.1} dBFS");
    let log = offline.director.take_log();
    assert!(log.contains(&"music-start: day".to_string()), "{log:?}");
    assert!(log.contains(&"piece: lane-doos-ya-lellee, day".to_string()));
    // The first song's first pass is on the oud, without any gap of a second.
    for second in frames.chunks(RATE as usize).skip(1) {
        assert!(decibels(rms(second)) > -50.0);
    }
}

#[test]
fn the_music_turns_to_aida_at_sunset() {
    let mut offline = Offline::new(RATE, recordings());
    let day = play(&mut offline, situation(Section::Day), 4.0);
    offline.director.take_log();
    let mut dusk = Vec::new();
    let mut waited = 0.0;
    let mut log = Vec::new();
    let march = "piece: aida-triumphal-march, dusk".to_string();
    while !log.contains(&march) && waited < 10.0 {
        dusk.extend(play(&mut offline, situation(Section::Dusk), FRAME_SECONDS));
        log.extend(offline.director.take_log());
        waited += FRAME_SECONDS;
    }
    // At the next bar line: within a bar of four crotchets at 96 a minute.
    assert!(
        waited <= 2.6,
        "the march started after {waited:.2} s: {log:?}"
    );
    assert_eq!(offline.director.section(), Some(Section::Dusk));
    dusk.extend(play(&mut offline, situation(Section::Dusk), 6.0));
    assert_clean(&day);
    assert_clean(&dusk);
    // The march is busier and louder than the songs of the day.
    let day_level = decibels(rms(&day[RATE as usize..]));
    let dusk_level = decibels(rms(&dusk[dusk.len() - 4 * RATE as usize..]));
    assert!(
        dusk_level > day_level,
        "{dusk_level:.1} ≤ {day_level:.1} dBFS"
    );
}

#[test]
fn effects_purr_and_the_end_of_the_day() {
    let mut offline = Offline::new(RATE, recordings());
    offline.director.set_music(false);
    let silent = play(&mut offline, situation(Section::Day), 0.5);
    assert_eq!(peak(&silent), 0.0, "neither music nor effects yet");

    offline
        .director
        .play_cues(&[Cue::Meow, Cue::LadderKnock, Cue::Footstep]);
    let effects = play(&mut offline, situation(Section::Day), 1.5);
    assert_clean(&effects);
    assert!(decibels(f64::from(peak(&effects))) > -20.0);

    let purring = Situation {
        purr: 1.0,
        ..situation(Section::Day)
    };
    let purr = play(&mut offline, purring, 3.0);
    assert_clean(&purr);
    let purr_level = decibels(rms(&purr[RATE as usize..]));
    assert!((-45.0..-12.0).contains(&purr_level), "{purr_level:.1} dBFS");
    let after = play(&mut offline, situation(Section::Day), 2.0);
    assert!(
        rms(&after[RATE as usize..]) < rms(&purr) * 0.01,
        "the purr stopped"
    );

    offline.director.play_cues(&[Cue::Victory]);
    let over = Situation {
        over: true,
        ..situation(Section::Day)
    };
    let fanfare = play(&mut offline, over, 4.0);
    assert_clean(&fanfare);
    assert!(decibels(rms(&fanfare[..2 * RATE as usize])) > -30.0);
    let log = offline.director.take_log();
    for entry in [
        "meow-",
        "ladder-knock-",
        "step-wood-",
        "purr-start",
        "purr-stop",
    ] {
        assert!(
            log.iter().any(|logged| logged.starts_with(entry)),
            "{entry}: {log:?}"
        );
    }
    assert_eq!(log.last().map(String::as_str), Some("victory-fanfare"));
}

#[test]
fn the_music_fades_when_the_game_is_over_and_stops_while_paused() {
    let mut offline = Offline::new(RATE, recordings());
    play(&mut offline, situation(Section::Day), 3.0);
    let paused = Situation {
        paused: true,
        ..situation(Section::Day)
    };
    let pause = play(&mut offline, paused, 1.0);
    assert_eq!(peak(&pause), 0.0, "silent while paused");
    let resumed = play(&mut offline, situation(Section::Day), 1.0);
    assert!(rms(&resumed) > 1e-3, "and carries on afterwards");

    let over = Situation {
        over: true,
        ..situation(Section::Day)
    };
    let fade = play(&mut offline, over, 3.0);
    let start = decibels(rms(&fade[..RATE as usize / 10]));
    let end = decibels(rms(&fade[fade.len() - RATE as usize / 2..]));
    assert!(end < start - 40.0, "faded from {start:.1} to {end:.1} dBFS");
    assert_eq!(offline.voices(), 0, "every note has ended");
}
