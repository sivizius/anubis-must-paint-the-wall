//! The transcribed melodies in `assets/music/` (format described in its
//! `README.md`): pitches, durations in beats, tempo and bar length.

use crate::json::Json;

/// A melody that the game plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    DoosYaLellee,
    YaBuLGelfee,
    MaMarrWaSakanee,
    AshikRaAMubtelee,
    AidaTriumphalMarch,
}

impl Piece {
    pub const ALL: [Self; 5] = [
        Self::DoosYaLellee,
        Self::YaBuLGelfee,
        Self::MaMarrWaSakanee,
        Self::AshikRaAMubtelee,
        Self::AidaTriumphalMarch,
    ];

    /// The file's name, without the directory and extension.
    pub fn name(self) -> &'static str {
        match self {
            Self::DoosYaLellee => "lane-doos-ya-lellee",
            Self::YaBuLGelfee => "lane-ya-bu-l-gelfee",
            Self::MaMarrWaSakanee => "lane-ma-marr-wa-sakanee",
            Self::AshikRaAMubtelee => "lane-ashik-ra-a-mubtelee",
            Self::AidaTriumphalMarch => "aida-triumphal-march",
        }
    }

    /// The melody's title, for the media controls (as in CREDITS.md).
    pub fn title(self) -> &'static str {
        match self {
            Self::DoosYaLellee => "Doos yá lellee",
            Self::YaBuLGelfee => "Ya-bu-l-gelfee",
            Self::MaMarrWaSakanee => "Má marr wa-sakánee habeebee",
            Self::AshikRaAMubtelee => "’A′shik ra-a mubtelee",
            Self::AidaTriumphalMarch => "Triumphal March from Aida",
        }
    }

    /// Who the melody is by, for the media controls.
    pub fn composer(self) -> &'static str {
        match self {
            Self::AidaTriumphalMarch => "Giuseppe Verdi",
            _ => "Egyptian song, after E. W. Lane",
        }
    }

    /// Where the site serves the file.
    pub fn url(self) -> String {
        format!("music/{}.json", self.name())
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// The melody's file, built into the program (the browser fetches it instead).
    pub fn json(self) -> &'static str {
        match self {
            Self::DoosYaLellee => include_str!("../../../assets/music/lane-doos-ya-lellee.json"),
            Self::YaBuLGelfee => include_str!("../../../assets/music/lane-ya-bu-l-gelfee.json"),
            Self::MaMarrWaSakanee => {
                include_str!("../../../assets/music/lane-ma-marr-wa-sakanee.json")
            }
            Self::AshikRaAMubtelee => {
                include_str!("../../../assets/music/lane-ashik-ra-a-mubtelee.json")
            }
            Self::AidaTriumphalMarch => {
                include_str!("../../../assets/music/aida-triumphal-march.json")
            }
        }
    }

    /// Every melody, read from the files built into the program.
    pub fn built_in_scores() -> crate::arrangement::Scores {
        Self::ALL.map(|piece| Score::from_json(piece.json()))
    }
}

/// A note or, without a pitch, a rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// MIDI note number (60 is middle C), or `None` for a rest.
    pub pitch: Option<i32>,
    /// Length in crotchets.
    pub beats: f64,
}

/// A melody with its tempo and metre.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    /// Crotchets per minute.
    pub tempo_bpm: f64,
    /// Crotchets per bar.
    pub beats_per_bar: f64,
    /// Length of the upbeat before the first bar line.
    pub pickup_beats: f64,
    pub notes: Vec<Note>,
}

/// Rounding of beat positions, e.g. of three triplet quavers written as 0.333333.
const BEAT_TOLERANCE: f64 = 1e-4;

impl Score {
    /// Length of the whole melody, in crotchets.
    pub fn total_beats(&self) -> f64 {
        self.notes.iter().map(|note| note.beats).sum()
    }

    /// The tonic, taken as the last note's pitch (every melody ends on it).
    pub fn tonic(&self) -> Option<i32> {
        self.notes.iter().rev().find_map(|note| note.pitch)
    }

    /// The first bar line at or after `beat`.
    pub fn next_bar_line(&self, beat: f64) -> f64 {
        if beat <= BEAT_TOLERANCE {
            return 0.0;
        }
        if beat <= self.pickup_beats + BEAT_TOLERANCE {
            return self.pickup_beats;
        }
        let bars = ((beat - self.pickup_beats - BEAT_TOLERANCE) / self.beats_per_bar).ceil();
        self.pickup_beats + bars * self.beats_per_bar
    }

    /// Where `beat` falls within its bar, from 0 (the downbeat) to the bar's length.
    pub fn position_in_bar(&self, beat: f64) -> f64 {
        let position = (beat - self.pickup_beats).rem_euclid(self.beats_per_bar);
        if self.beats_per_bar - position < BEAT_TOLERANCE {
            0.0
        } else {
            position
        }
    }

    /// The notes from `from` beats up to (not including) `to`, as (start beat, note), cut to fit.
    pub fn notes_between(&self, from: f64, to: f64) -> Vec<(f64, Note)> {
        let mut start = 0.0;
        let mut notes = Vec::new();
        for note in &self.notes {
            let end = start + note.beats;
            if end > from + BEAT_TOLERANCE && start < to - BEAT_TOLERANCE {
                let clipped_start = start.max(from);
                let beats = end.min(to) - clipped_start;
                notes.push((clipped_start - from, Note { beats, ..*note }));
            }
            start = end;
        }
        notes
    }

    /// The last `beats` of the melody, without the rests at its end.
    pub fn ending(&self, beats: f64) -> Vec<(f64, Note)> {
        let trailing_rest: f64 = self
            .notes
            .iter()
            .rev()
            .take_while(|note| note.pitch.is_none())
            .map(|note| note.beats)
            .sum();
        let end = self.total_beats() - trailing_rest;
        self.notes_between(end - beats, end)
    }

    /// Reads a melody in the format of `assets/music/README.md`; `None` if anything is missing.
    pub fn from_json(text: &str) -> Option<Self> {
        let json = Json::parse(text)?;
        let number = |object: &Json, key: &str| object.member(key).and_then(Json::as_f64);
        let time_signature = json.member("time_signature")?.as_array()?;
        let notes = json
            .member("notes")?
            .as_array()?
            .iter()
            .map(|note| {
                let pitch = match note.member("pitch")? {
                    Json::String(name) => Some(parse_pitch(name)?),
                    Json::Null => None,
                    _ => return None,
                };
                let beats = number(note, "beats").filter(|beats| *beats > 0.0)?;
                Some(Note { pitch, beats })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Score {
            tempo_bpm: number(&json, "tempo_bpm").filter(|tempo| *tempo > 0.0)?,
            beats_per_bar: crotchets_per_bar(time_signature)?,
            pickup_beats: number(&json, "pickup_beats").unwrap_or(0.0),
            notes,
        })
    }
}

/// The length of a bar in crotchets, from a time signature such as `[6, 8]`.
fn crotchets_per_bar(time_signature: &[Json]) -> Option<f64> {
    let beats = time_signature.first()?.as_f64()?;
    let beat_value = time_signature.get(1)?.as_f64()?;
    let crotchets = beats * 4.0 / beat_value;
    (crotchets > 0.0 && crotchets.is_finite()).then_some(crotchets)
}

/// Semitones above C of the natural notes, `C` to `B`.
const NATURAL_NOTES: [(char, i32); 7] = [
    ('C', 0),
    ('D', 2),
    ('E', 4),
    ('F', 5),
    ('G', 7),
    ('A', 9),
    ('B', 11),
];
/// MIDI number of C in octave 0 (so that `C4`, middle C, is 60).
const MIDI_C0: i32 = 12;
const SEMITONES_PER_OCTAVE: i32 = 12;

/// The MIDI number of a pitch in scientific notation, such as `C4`, `F#4` or `Bb4`.
pub fn parse_pitch(name: &str) -> Option<i32> {
    let mut chars = name.chars();
    let letter = chars.next()?;
    let (_, natural) = NATURAL_NOTES.iter().find(|(note, _)| *note == letter)?;
    let rest = chars.as_str();
    let (accidental, octave) = match rest.chars().next()? {
        '#' => (1, &rest[1..]),
        'b' => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let octave: i32 = octave.parse().ok()?;
    Some(MIDI_C0 + octave * SEMITONES_PER_OCTAVE + natural + accidental)
}

/// Concert pitch: A4 (MIDI 69) at 440 Hz.
const A4_MIDI: f64 = 69.0;
const A4_FREQUENCY: f64 = 440.0;

/// The frequency of a MIDI note number, in equal temperament.
pub fn frequency(midi: f64) -> f64 {
    A4_FREQUENCY * 2_f64.powf((midi - A4_MIDI) / f64::from(SEMITONES_PER_OCTAVE))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A score from (pitch, beats) pairs, for tests.
    pub fn score(tempo_bpm: f64, pickup_beats: f64, notes: &[(Option<&str>, f64)]) -> Score {
        Score {
            tempo_bpm,
            beats_per_bar: 4.0,
            pickup_beats,
            notes: notes
                .iter()
                .map(|&(pitch, beats)| Note {
                    pitch: pitch.map(|name| parse_pitch(name).expect("a valid pitch")),
                    beats,
                })
                .collect(),
        }
    }

    #[test]
    fn reads_a_melody() {
        let text = r#"{
            "title": "A test", "tempo_bpm": 96, "time_signature": [6, 8], "pickup_beats": 0.5,
            "notes": [{ "pitch": "D5", "beats": 0.5 }, { "pitch": null, "beats": 1 }]
        }"#;
        let score = Score::from_json(text).expect("a valid melody");
        assert_eq!(score.tempo_bpm, 96.0);
        assert_eq!(score.beats_per_bar, 3.0, "six quavers");
        assert_eq!(score.pickup_beats, 0.5);
        let rest = Note {
            pitch: None,
            beats: 1.0,
        };
        let d5 = Note {
            pitch: Some(74),
            beats: 0.5,
        };
        assert_eq!(score.notes, [d5, rest]);
        let without_upbeat = text.replace(r#""pickup_beats": 0.5,"#, "");
        assert_eq!(
            Score::from_json(&without_upbeat).map(|score| score.pickup_beats),
            Some(0.0)
        );
    }

    #[test]
    fn rejects_broken_melodies() {
        let valid = r#"{"tempo_bpm": 96, "time_signature": [4, 4], "notes": [{"pitch": "C4", "beats": 1}]}"#;
        assert!(Score::from_json(valid).is_some());
        for (from, to) in [
            ("96", "0"),
            ("96", r#""fast""#),
            ("[4, 4]", "[4]"),
            ("[4, 4]", "[4, 0]"),
            ("[4, 4]", r#""4/4""#),
            (r#""C4""#, r#""H4""#),
            (r#""C4""#, "60"),
            (r#""beats": 1"#, r#""beats": 0"#),
            (r#""beats": 1"#, r#""length": 1"#),
            (r#""pitch""#, r#""note""#),
            (r#""notes""#, r#""tune""#),
            ("}]}", "}]"),
        ] {
            let broken = valid.replacen(from, to, 1);
            assert_eq!(Score::from_json(&broken), None, "{broken}");
        }
    }

    #[test]
    fn every_melody_of_the_game_can_be_read() {
        let scores = Piece::built_in_scores();
        for piece in Piece::ALL {
            let Some(score) = &scores[piece.index()] else {
                panic!("{}", piece.name());
            };
            assert!(score.total_beats() > 8.0, "{}", piece.name());
            assert!(score.tonic().is_some());
            assert_eq!(piece.url(), format!("music/{}.json", piece.name()));
            assert!(!piece.title().is_empty() && !piece.composer().is_empty());
        }
    }

    #[test]
    fn parses_pitches() {
        assert_eq!(parse_pitch("C4"), Some(60));
        assert_eq!(parse_pitch("A4"), Some(69));
        assert_eq!(parse_pitch("F#4"), Some(66));
        assert_eq!(parse_pitch("Ab4"), Some(68));
        assert_eq!(parse_pitch("Db5"), Some(73));
        assert_eq!(parse_pitch("B3"), Some(59));
        for invalid in ["", "H4", "C", "C#", "Cx4", "c4"] {
            assert_eq!(parse_pitch(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn concert_pitch() {
        assert!((frequency(69.0) - 440.0).abs() < 1e-9);
        assert!((frequency(57.0) - 220.0).abs() < 1e-9);
        assert!((frequency(60.0) - 261.6256).abs() < 1e-3);
    }

    #[test]
    fn bar_lines_follow_the_upbeat() {
        let tune = score(96.0, 1.0, &[(Some("C5"), 1.0), (Some("D5"), 8.0)]);
        assert_eq!(tune.total_beats(), 9.0);
        assert_eq!(tune.next_bar_line(0.0), 0.0);
        assert_eq!(tune.next_bar_line(0.5), 1.0);
        assert_eq!(tune.next_bar_line(1.0), 1.0);
        assert_eq!(tune.next_bar_line(1.2), 5.0);
        assert_eq!(tune.next_bar_line(5.00001), 5.0, "rounding of triplets");
        assert_eq!(
            tune.position_in_bar(0.0),
            3.0,
            "the upbeat ends the bar before"
        );
        assert_eq!(tune.position_in_bar(1.0), 0.0);
        assert_eq!(tune.position_in_bar(3.5), 2.5);
        assert_eq!(tune.position_in_bar(4.99999), 0.0);
    }

    #[test]
    fn the_tonic_is_the_last_note() {
        let tune = score(
            72.0,
            0.0,
            &[(Some("G4"), 1.0), (Some("E4"), 1.0), (None, 2.0)],
        );
        assert_eq!(tune.tonic(), parse_pitch("E4"));
    }

    #[test]
    fn the_ending_leaves_out_the_final_rest() {
        let tune = score(
            72.0,
            0.0,
            &[
                (Some("A4"), 2.0),
                (Some("G4"), 1.0),
                (Some("F#4"), 0.5),
                (Some("E4"), 1.0),
                (None, 2.0),
            ],
        );
        let ending = tune.ending(2.0);
        let pitches: Vec<_> = ending.iter().map(|(_, note)| note.pitch).collect();
        assert_eq!(
            pitches,
            [parse_pitch("G4"), parse_pitch("F#4"), parse_pitch("E4")]
        );
        assert_eq!(ending[0].0, 0.0);
        assert_eq!(ending[0].1.beats, 0.5, "cut to fit");
        assert_eq!(ending[2].0, 1.0);
    }
}
