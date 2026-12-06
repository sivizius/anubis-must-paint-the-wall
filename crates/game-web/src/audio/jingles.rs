//! The short tunes at the end of the day, taken from the transcribed melodies:
//! a fanfare on the opening of the *Aida* trumpet theme when the wall is
//! finished, and the last phrase of Lane's “’A′shik ra-a mubtelee”, slow and an
//! octave lower, when the cat knocked over the bucket or night fell.

use super::arrangement::{Drum, MusicEvent, Voice};
use super::score::Score;

/// The fanfare: the first two bars of the theme, brisker than the march.
const FANFARE_BEATS: f64 = 8.0;
const FANFARE_TEMPO_BPM: f64 = 132.0;
/// The closing chord on the tonic: root, third, fifth and the octave below, held this long.
const FANFARE_CHORD: [i32; 4] = [0, 4, 7, -12];
const FANFARE_CHORD_BEATS: f64 = 3.0;
const FANFARE_VELOCITY: f64 = 0.8;
const FANFARE_CHORD_VELOCITY: f64 = 0.55;
/// A drum roll leading into the chord, on the last beat.
const FANFARE_ROLL: [f64; 4] = [0.0, 0.25, 0.5, 0.75];

/// The losing phrase: the song's last three crotchets, slowly and an octave lower.
const LOSING_BEATS: f64 = 3.0;
const LOSING_TEMPO_BPM: f64 = 40.0;
const LOSING_TRANSPOSE: i32 = -12;
const LOSING_VELOCITY: f64 = 0.75;
/// The last note rings on this many times as long.
const LOSING_LAST_NOTE_STRETCH: f64 = 2.5;

/// A melody note at `beat` of a tune at `tempo_bpm` that starts at `start`.
fn note_at(
    start: f64,
    tempo_bpm: f64,
    beat: f64,
    beats: f64,
    pitch: i32,
    voice: Voice,
    velocity: f64,
) -> MusicEvent {
    let seconds_per_beat = 60.0 / tempo_bpm;
    MusicEvent::Note {
        time: start + beat * seconds_per_beat,
        pitch,
        duration: beats * seconds_per_beat,
        voice,
        velocity,
    }
}

fn drum_at(start: f64, tempo_bpm: f64, beat: f64, drum: Drum, velocity: f64) -> MusicEvent {
    MusicEvent::Drum {
        time: start + beat * 60.0 / tempo_bpm,
        drum,
        velocity,
    }
}

/// The victory fanfare from the *Aida* theme (`march`), starting at `start`.
pub fn victory_fanfare(march: &Score, start: f64) -> Vec<MusicEvent> {
    let tempo = FANFARE_TEMPO_BPM;
    let mut events = Vec::new();
    for (beat, note) in march.notes_between(0.0, FANFARE_BEATS) {
        if let Some(pitch) = note.pitch {
            for (voice, interval) in [(Voice::Horn, 0), (Voice::Horn, -12)] {
                events.push(note_at(
                    start,
                    tempo,
                    beat,
                    note.beats,
                    pitch + interval,
                    voice,
                    FANFARE_VELOCITY,
                ));
            }
        }
    }
    for beat in 0..FANFARE_BEATS as u32 - 1 {
        events.push(drum_at(start, tempo, f64::from(beat), Drum::Dum, 0.5));
    }
    for (index, offset) in FANFARE_ROLL.iter().enumerate() {
        let velocity = 0.3 + 0.1 * index as f64;
        events.push(drum_at(
            start,
            tempo,
            FANFARE_BEATS - 1.0 + offset,
            Drum::Tak,
            velocity,
        ));
    }
    let tonic = march.tonic().unwrap_or_default();
    for interval in FANFARE_CHORD {
        events.push(note_at(
            start,
            tempo,
            FANFARE_BEATS,
            FANFARE_CHORD_BEATS,
            tonic + interval,
            Voice::Horn,
            FANFARE_CHORD_VELOCITY,
        ));
    }
    events.push(drum_at(start, tempo, FANFARE_BEATS, Drum::Dum, 0.9));
    events.sort_by(|a, b| a.time().total_cmp(&b.time()));
    events
}

/// The losing phrase from the end of a Lane `song`, starting at `start`.
pub fn losing_phrase(song: &Score, start: f64) -> Vec<MusicEvent> {
    let tempo = LOSING_TEMPO_BPM;
    let ending = song.ending(LOSING_BEATS);
    let last = ending.len().saturating_sub(1);
    let mut events: Vec<_> = ending
        .iter()
        .enumerate()
        .filter_map(|(index, &(beat, note))| {
            let stretch = if index == last {
                LOSING_LAST_NOTE_STRETCH
            } else {
                1.0
            };
            let pitch = note.pitch? + LOSING_TRANSPOSE;
            Some(note_at(
                start,
                tempo,
                beat,
                note.beats * stretch,
                pitch,
                Voice::Oud,
                LOSING_VELOCITY,
            ))
        })
        .collect();
    events.insert(0, drum_at(start, tempo, 0.0, Drum::Dum, 0.6));
    if let Some(&(beat, _)) = ending.last() {
        events.push(drum_at(start, tempo, beat, Drum::Dum, 0.4));
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::score::parse_pitch;
    use crate::audio::score::tests::score;

    fn pitches(events: &[MusicEvent], wanted: Voice) -> Vec<i32> {
        events
            .iter()
            .filter_map(|event| match *event {
                MusicEvent::Note { pitch, voice, .. } if voice == wanted => Some(pitch),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_fanfare_plays_the_opening_of_the_march_and_ends_on_the_tonic_chord() {
        let march = score(
            72.0,
            0.0,
            &[
                (Some("Ab4"), 3.0),
                (Some("Bb4"), 1.0),
                (Some("C5"), 4.0),
                (Some("Db5"), 4.0),
                (Some("Ab4"), 4.0),
            ],
        );
        let events = victory_fanfare(&march, 2.0);
        let horn = pitches(&events, Voice::Horn);
        assert_eq!(
            horn[..6],
            [68, 56, 70, 58, 72, 60],
            "two horns, an octave apart"
        );
        assert!(!horn.contains(&73), "only the first two bars");
        assert_eq!(horn[6..], [68, 72, 75, 56], "the chord on A♭");
        assert_eq!(events[0].time(), 2.0);
        let chord_time = 2.0 + 8.0 * 60.0 / FANFARE_TEMPO_BPM;
        assert!(
            (events.last().map(MusicEvent::time).unwrap_or_default() - chord_time).abs() < 1e-9
        );
        assert!(
            events
                .windows(2)
                .all(|pair| pair[0].time() <= pair[1].time())
        );
    }

    #[test]
    fn the_losing_phrase_is_the_end_of_a_song_slow_and_low() {
        let song = score(
            72.0,
            2.0,
            &[
                (Some("E4"), 1.0),
                (Some("A4"), 1.0),
                (Some("G4"), 0.5),
                (Some("F#4"), 0.5),
                (Some("E4"), 1.0),
                (None, 1.0),
            ],
        );
        let events = losing_phrase(&song, 0.0);
        let low = |name| parse_pitch(name).map(|pitch| pitch - 12);
        let expected: Vec<_> = ["A4", "G4", "F#4", "E4"]
            .into_iter()
            .filter_map(low)
            .collect();
        assert_eq!(pitches(&events, Voice::Oud), expected);
        let MusicEvent::Note { time, duration, .. } = events[events.len() - 2] else {
            panic!("the last note comes before the last drum stroke");
        };
        let seconds_per_beat = 60.0 / LOSING_TEMPO_BPM;
        assert!((time - 2.0 * seconds_per_beat).abs() < 1e-9);
        assert!((duration - LOSING_LAST_NOTE_STRETCH * seconds_per_beat).abs() < 1e-9);
    }
}
