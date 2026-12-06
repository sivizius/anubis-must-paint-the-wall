//! The background music: which melody plays when, on which instruments, with
//! which drum pattern; turned into timed events for the synthesiser.
//!
//! During the day, the four songs E. W. Lane noted in Cairo take turns, each
//! played twice: first on the oud, then on the ney with the oud an octave
//! below, over a drone on the song's tonic and a quiet frame drum. From sunset,
//! the trumpet theme of Verdi's *Aida* takes over: faster, on a horn with the
//! oud below, over a darker drone and a busier drum, played in A♭ and then, as
//! in Verdi's score, in B. The music changes at the next bar line.

use super::score::{Piece, Score};

/// Part of the day, as far as the music is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Day,
    /// From sunset on: more dramatic.
    Dusk,
}

/// The time of day the music turns dramatic: when the sky turns orange.
pub const DUSK_FROM: f64 = 0.76;

impl Section {
    /// The section at time of day `day_progress` (0 to 1).
    pub fn at(day_progress: f64) -> Self {
        if day_progress >= DUSK_FROM {
            Self::Dusk
        } else {
            Self::Day
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Dusk => "dusk",
        }
    }

    fn playlist(self) -> &'static [Play] {
        match self {
            Self::Day => &DAY_PLAYLIST,
            Self::Dusk => &DUSK_PLAYLIST,
        }
    }
}

/// An instrument that plays melodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// Plucked, like an oud or a lyre.
    Oud,
    /// A reed flute.
    Ney,
    /// A bright, brassy horn, like the trumpets found in Tutankhamun's tomb.
    Horn,
}

/// The strokes of the frame drum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    /// Low, in the middle of the skin.
    Dum,
    /// High, at the rim.
    Tak,
}

/// Something for the synthesiser to play, at a time on the audio clock (seconds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MusicEvent {
    /// A piece starts: the drone changes to its tonic (`root`, a MIDI number).
    PieceStart {
        time: f64,
        piece: Piece,
        root: i32,
        dark: bool,
    },
    Note {
        time: f64,
        /// MIDI note number.
        pitch: i32,
        duration: f64,
        voice: Voice,
        /// Loudness, from 0 to 1.
        velocity: f64,
    },
    Drum {
        time: f64,
        drum: Drum,
        velocity: f64,
    },
}

impl MusicEvent {
    pub fn time(&self) -> f64 {
        match *self {
            Self::PieceStart { time, .. } | Self::Note { time, .. } | Self::Drum { time, .. } => {
                time
            }
        }
    }
}

/// One entry of a playlist: a piece, and which pass of it (arranged differently).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Play {
    piece: Piece,
    pass: u8,
}

const fn play(piece: Piece, pass: u8) -> Play {
    Play { piece, pass }
}

const DAY_PLAYLIST: [Play; 8] = [
    play(Piece::DoosYaLellee, 0),
    play(Piece::DoosYaLellee, 1),
    play(Piece::YaBuLGelfee, 0),
    play(Piece::YaBuLGelfee, 1),
    play(Piece::MaMarrWaSakanee, 0),
    play(Piece::MaMarrWaSakanee, 1),
    play(Piece::AshikRaAMubtelee, 0),
    play(Piece::AshikRaAMubtelee, 1),
];
const DUSK_PLAYLIST: [Play; 2] = [
    play(Piece::AidaTriumphalMarch, 0),
    play(Piece::AidaTriumphalMarch, 1),
];

/// A stroke of a drum pattern: where in the bar (in crotchets), which stroke, how loud.
type DrumHit = (f64, Drum, f64);

/// A gentle pattern for the day: dum, tak, dum, tak.
const DAY_DRUMS: [DrumHit; 4] = [
    (0.0, Drum::Dum, 0.5),
    (1.5, Drum::Tak, 0.25),
    (2.0, Drum::Dum, 0.35),
    (3.0, Drum::Tak, 0.3),
];
/// The maqsum rhythm, filled in with more taks and a dum leading into the next bar.
const DUSK_DRUMS: [DrumHit; 8] = [
    (0.0, Drum::Dum, 0.9),
    (0.5, Drum::Tak, 0.5),
    (1.0, Drum::Tak, 0.35),
    (1.5, Drum::Tak, 0.6),
    (2.0, Drum::Dum, 0.8),
    (2.5, Drum::Tak, 0.35),
    (3.0, Drum::Tak, 0.65),
    (3.5, Drum::Dum, 0.55),
];
/// The drums are checked on every quaver.
const DRUM_GRID: f64 = 0.5;

/// How a pass of a piece is played.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rendition {
    lead: Voice,
    /// A second voice doubling the melody, this many semitones away.
    doubling: Option<(Voice, i32)>,
    transpose: i32,
    tempo_factor: f64,
    drums: &'static [DrumHit],
    dark: bool,
}

/// From A♭ to B major, as the trumpets' second entry in Verdi's score.
const SECOND_ENTRY_TRANSPOSE: i32 = 3;
/// The march is played this much faster than printed (crotchet = 72).
const DUSK_TEMPO_FACTOR: f64 = 1.4;
const OCTAVE: i32 = 12;

fn rendition(section: Section, pass: u8) -> Rendition {
    match (section, pass) {
        (Section::Day, 0) => Rendition {
            lead: Voice::Oud,
            doubling: None,
            transpose: 0,
            tempo_factor: 1.0,
            drums: &DAY_DRUMS,
            dark: false,
        },
        (Section::Day, _) => Rendition {
            lead: Voice::Ney,
            doubling: Some((Voice::Oud, -OCTAVE)),
            ..rendition(Section::Day, 0)
        },
        (Section::Dusk, pass) => Rendition {
            lead: Voice::Horn,
            doubling: Some((Voice::Oud, -OCTAVE)),
            transpose: if pass == 0 { 0 } else { SECOND_ENTRY_TRANSPOSE },
            tempo_factor: DUSK_TEMPO_FACTOR,
            drums: &DUSK_DRUMS,
            dark: true,
        },
    }
}

/// Loudness of melody notes, stronger on the downbeat; the doubling voice is quieter.
const NOTE_VELOCITY: f64 = 0.7;
const DOWNBEAT_VELOCITY: f64 = 0.85;
const DOUBLING_VELOCITY: f64 = 0.45;
/// The drone sits this low: the tonic is moved into the octave from G2 (MIDI 43) up.
const DRONE_LOWEST: i32 = 43;
/// Beat positions closer than this count as the same (triplets are rounded in the files).
const BEAT_TOLERANCE: f64 = 1e-4;
/// The most events one call produces, in case of a broken score.
const MAX_EVENTS_PER_FILL: usize = 512;

/// The earlier of two optional beats.
fn earliest(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The scores, as far as they are loaded.
pub type Scores = [Option<Score>; Piece::ALL.len()];

/// Plays the music from a start time on, one stretch at a time.
#[derive(Clone, Debug)]
pub struct Arranger {
    section: Section,
    /// The section to change to at the next bar line, if any.
    wanted: Section,
    /// Which entry of the section's playlist plays.
    position: usize,
    /// When the current piece started (or starts), on the audio clock.
    piece_start: f64,
    seconds_per_beat: f64,
    /// Whether the piece's start was announced.
    started: bool,
    /// The next note to play, and the beat it starts on.
    next_note: usize,
    note_beat: f64,
    /// The next quaver at which to check the drum pattern.
    drum_beat: f64,
    /// The bar line at which the section changes.
    switch_beat: Option<f64>,
}

impl Arranger {
    /// Music for `section`, starting at `time` on the audio clock.
    pub fn new(section: Section, time: f64) -> Self {
        Self {
            section,
            wanted: section,
            position: 0,
            piece_start: time,
            seconds_per_beat: 0.0,
            started: false,
            next_note: 0,
            note_beat: 0.0,
            drum_beat: 0.0,
            switch_beat: None,
        }
    }

    /// The section playing now.
    pub fn section(&self) -> Section {
        self.section
    }

    /// Changes to `section` at the next bar line (or right away, before the first note).
    pub fn change_to(&mut self, section: Section) {
        if section != self.wanted {
            self.wanted = section;
            self.switch_beat = None;
        }
    }

    /// Whether the next event should already have been played at `now`, e.g. after the
    /// page was in the background; the music then has to start afresh.
    pub fn is_behind(&self, now: f64) -> bool {
        self.started && self.time_of(self.note_beat.min(self.drum_beat)) < now
    }

    /// Appends everything that starts before `until` (audio clock) to `out`.
    /// Pieces whose score is not loaded are skipped.
    pub fn fill(&mut self, until: f64, scores: &Scores, out: &mut Vec<MusicEvent>) {
        let playable = |section: Section| {
            section
                .playlist()
                .iter()
                .any(|play| scores[play.piece.index()].is_some())
        };
        for _ in 0..MAX_EVENTS_PER_FILL {
            let changing = self.wanted != self.section && playable(self.wanted);
            if !playable(self.section) && !changing {
                return;
            }
            let play = self.play();
            let Some(score) = &scores[play.piece.index()] else {
                if changing {
                    self.switch_section(self.piece_start);
                } else {
                    self.next_piece(self.piece_start);
                }
                continue;
            };
            if !self.started {
                if changing {
                    self.switch_section(self.piece_start);
                    continue;
                }
                if self.piece_start >= until {
                    return;
                }
                self.start(play, score, out);
            }
            let note_due = (self.next_note < score.notes.len()).then_some(self.note_beat);
            let drum_due =
                (self.drum_beat < score.total_beats() - BEAT_TOLERANCE).then_some(self.drum_beat);
            let Some(next_beat) = earliest(note_due, drum_due) else {
                let end = self.time_of(score.total_beats());
                if changing {
                    self.switch_section(end);
                } else {
                    self.next_piece(end);
                }
                continue;
            };
            if changing {
                let switch_beat = *self
                    .switch_beat
                    .get_or_insert_with(|| score.next_bar_line(next_beat));
                if next_beat >= switch_beat - BEAT_TOLERANCE {
                    self.switch_section(self.time_of(switch_beat));
                    continue;
                }
            }
            if self.time_of(next_beat) >= until {
                return;
            }
            let rendition = rendition(self.section, play.pass);
            if note_due == Some(next_beat) {
                self.play_note(score, &rendition, out);
            } else {
                self.play_drums(score, &rendition, out);
            }
        }
    }

    /// Starts the wanted section's playlist at `time`.
    fn switch_section(&mut self, time: f64) {
        self.section = self.wanted;
        self.position = 0;
        self.restart_at(time);
    }

    fn play(&self) -> Play {
        let playlist = self.section.playlist();
        playlist[self.position % playlist.len()]
    }

    fn time_of(&self, beat: f64) -> f64 {
        self.piece_start + beat * self.seconds_per_beat
    }

    fn restart_at(&mut self, time: f64) {
        self.piece_start = time;
        self.started = false;
        self.next_note = 0;
        self.note_beat = 0.0;
        self.drum_beat = 0.0;
        self.switch_beat = None;
    }

    fn next_piece(&mut self, time: f64) {
        self.position = (self.position + 1) % self.section.playlist().len();
        self.restart_at(time);
    }

    fn start(&mut self, play: Play, score: &Score, out: &mut Vec<MusicEvent>) {
        let rendition = rendition(self.section, play.pass);
        self.seconds_per_beat = 60.0 / (score.tempo_bpm * rendition.tempo_factor);
        self.started = true;
        let tonic = score.tonic().unwrap_or(DRONE_LOWEST) + rendition.transpose;
        out.push(MusicEvent::PieceStart {
            time: self.piece_start,
            piece: play.piece,
            root: DRONE_LOWEST + (tonic - DRONE_LOWEST).rem_euclid(OCTAVE),
            dark: rendition.dark,
        });
    }

    fn play_note(&mut self, score: &Score, rendition: &Rendition, out: &mut Vec<MusicEvent>) {
        let note = score.notes[self.next_note];
        let time = self.time_of(self.note_beat);
        if let Some(pitch) = note.pitch {
            let pitch = pitch + rendition.transpose;
            let duration = note.beats * self.seconds_per_beat;
            let on_downbeat = score.position_in_bar(self.note_beat) == 0.0;
            let velocity = if on_downbeat {
                DOWNBEAT_VELOCITY
            } else {
                NOTE_VELOCITY
            };
            out.push(MusicEvent::Note {
                time,
                pitch,
                duration,
                voice: rendition.lead,
                velocity,
            });
            if let Some((voice, interval)) = rendition.doubling {
                out.push(MusicEvent::Note {
                    time,
                    pitch: pitch + interval,
                    duration,
                    voice,
                    velocity: velocity * DOUBLING_VELOCITY,
                });
            }
        }
        self.next_note += 1;
        self.note_beat += note.beats;
    }

    fn play_drums(&mut self, score: &Score, rendition: &Rendition, out: &mut Vec<MusicEvent>) {
        let position = score.position_in_bar(self.drum_beat);
        let hit = rendition
            .drums
            .iter()
            .find(|(at, _, _)| (at - position).abs() < BEAT_TOLERANCE);
        if let Some(&(_, drum, velocity)) = hit {
            out.push(MusicEvent::Drum {
                time: self.time_of(self.drum_beat),
                drum,
                velocity,
            });
        }
        self.drum_beat += DRUM_GRID;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::score::tests::score;

    /// A short tune for every piece: one bar after a crotchet upbeat, ending on its tonic.
    fn scores() -> Scores {
        let tune = score(
            60.0,
            1.0,
            &[
                (Some("D4"), 1.0),
                (Some("E4"), 2.0),
                (None, 1.0),
                (Some("C4"), 1.0),
            ],
        );
        let march = score(
            72.0,
            0.0,
            &[(Some("Ab4"), 3.0), (Some("C5"), 1.0), (Some("Ab4"), 4.0)],
        );
        [
            Some(tune.clone()),
            Some(tune.clone()),
            Some(tune.clone()),
            Some(tune),
            Some(march),
        ]
    }

    fn events_until(arranger: &mut Arranger, until: f64, scores: &Scores) -> Vec<MusicEvent> {
        let mut events = Vec::new();
        arranger.fill(until, scores, &mut events);
        events
    }

    fn piece_starts(events: &[MusicEvent]) -> Vec<(f64, Piece)> {
        events
            .iter()
            .filter_map(|event| match *event {
                MusicEvent::PieceStart { time, piece, .. } => Some((time, piece)),
                _ => None,
            })
            .collect()
    }

    fn drums_in(events: &[MusicEvent], from: f64, to: f64) -> usize {
        events
            .iter()
            .filter(|event| matches!(event, MusicEvent::Drum { .. }))
            .filter(|event| event.time() >= from && event.time() < to)
            .count()
    }

    #[test]
    fn the_day_switches_to_dusk_at_sunset() {
        assert_eq!(Section::at(0.5), Section::Day);
        assert_eq!(Section::at(0.759), Section::Day);
        assert_eq!(Section::at(DUSK_FROM), Section::Dusk);
        assert_eq!(Section::at(1.0), Section::Dusk);
    }

    #[test]
    fn the_songs_follow_each_other_without_a_gap() {
        let scores = scores();
        let mut arranger = Arranger::new(Section::Day, 10.0);
        let events = events_until(&mut arranger, 10.0 + 5.0 * 9.0, &scores);
        let starts = piece_starts(&events);
        // Five beats at 60 crotchets per minute: a piece every five seconds.
        let expected: Vec<_> = (0..9).map(|n| 10.0 + 5.0 * f64::from(n)).collect();
        let times: Vec<_> = starts.iter().map(|(time, _)| *time).collect();
        assert_eq!(times, expected);
        let pieces: Vec<_> = starts.iter().map(|(_, piece)| *piece).collect();
        assert_eq!(
            pieces[..3],
            [Piece::DoosYaLellee, Piece::DoosYaLellee, Piece::YaBuLGelfee]
        );
        assert_eq!(pieces[8], Piece::DoosYaLellee, "the playlist loops");
        assert!(
            events
                .windows(2)
                .all(|pair| pair[0].time() <= pair[1].time())
        );
    }

    #[test]
    fn filling_continues_where_it_stopped() {
        let scores = scores();
        let mut whole = Arranger::new(Section::Day, 0.0);
        let at_once = events_until(&mut whole, 30.0, &scores);
        let mut stepwise = Arranger::new(Section::Day, 0.0);
        let mut in_steps = Vec::new();
        for step in 1..=300 {
            stepwise.fill(f64::from(step) * 0.1, &scores, &mut in_steps);
        }
        assert_eq!(at_once, in_steps);
    }

    #[test]
    fn the_second_pass_is_on_the_ney_with_the_oud_below() {
        let scores = scores();
        let mut arranger = Arranger::new(Section::Day, 0.0);
        let events = events_until(&mut arranger, 10.0, &scores);
        let voices_at = |time: f64| -> Vec<(Voice, i32)> {
            events
                .iter()
                .filter_map(|event| match *event {
                    MusicEvent::Note {
                        time: t,
                        voice,
                        pitch,
                        ..
                    } if t == time => Some((voice, pitch)),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(voices_at(0.0), [(Voice::Oud, 62)]);
        assert_eq!(voices_at(5.0), [(Voice::Ney, 62), (Voice::Oud, 50)]);
    }

    #[test]
    fn the_drone_follows_the_tonic() {
        let scores = scores();
        let mut arranger = Arranger::new(Section::Day, 0.0);
        let events = events_until(&mut arranger, 1.0, &scores);
        assert_eq!(
            events[0],
            MusicEvent::PieceStart {
                time: 0.0,
                piece: Piece::DoosYaLellee,
                root: 48, // C3
                dark: false,
            }
        );
    }

    #[test]
    fn dusk_starts_at_the_next_bar_line_faster_and_with_more_drums() {
        let scores = scores();
        let mut arranger = Arranger::new(Section::Day, 0.0);
        let mut events = events_until(&mut arranger, 1.5, &scores);
        arranger.change_to(Section::Dusk);
        arranger.fill(30.0, &scores, &mut events);
        assert_eq!(arranger.section(), Section::Dusk);

        // The upbeat ends at 1 s, the first bar at 5 s: the march starts there.
        let starts = piece_starts(&events);
        assert_eq!(starts[1], (5.0, Piece::AidaTriumphalMarch));
        assert!(!events.iter().any(|event| event.time() > 1.5
            && event.time() < 5.0
            && matches!(event, MusicEvent::PieceStart { .. })),);
        let MusicEvent::PieceStart { root, dark, .. } = events
            .iter()
            .find(|event| {
                matches!(
                    event,
                    MusicEvent::PieceStart {
                        piece: Piece::AidaTriumphalMarch,
                        ..
                    }
                )
            })
            .copied()
            .expect("the march starts")
        else {
            unreachable!()
        };
        assert!(dark);
        assert_eq!(root, 44, "A♭2");

        // Eight crotchets at 72 × 1.4 per minute.
        let march_length = 8.0 * 60.0 / (72.0 * DUSK_TEMPO_FACTOR);
        assert!((starts[2].0 - (5.0 + march_length)).abs() < 1e-9);
        let bar = 4.0 * 60.0 / (72.0 * DUSK_TEMPO_FACTOR);
        assert_eq!(drums_in(&events, 1.0, 5.0), DAY_DRUMS.len());
        assert_eq!(drums_in(&events, 5.0, 5.0 + bar - 1e-9), DUSK_DRUMS.len());
    }

    #[test]
    fn the_march_comes_back_a_minor_third_higher() {
        let scores = scores();
        let mut arranger = Arranger::new(Section::Dusk, 0.0);
        let events = events_until(&mut arranger, 20.0, &scores);
        let horn_pitches: Vec<_> = events
            .iter()
            .filter_map(|event| match *event {
                MusicEvent::Note {
                    voice: Voice::Horn,
                    pitch,
                    ..
                } => Some(pitch),
                _ => None,
            })
            .collect();
        assert_eq!(horn_pitches[..6], [68, 72, 68, 71, 75, 71]);
    }

    #[test]
    fn nothing_plays_before_the_scores_are_loaded() {
        let none: Scores = Default::default();
        let mut arranger = Arranger::new(Section::Day, 0.0);
        assert!(events_until(&mut arranger, 100.0, &none).is_empty());
        let mut only_the_march = none.clone();
        only_the_march[Piece::AidaTriumphalMarch.index()] = scores()[4].clone();
        assert!(events_until(&mut arranger, 100.0, &only_the_march).is_empty());
        arranger.change_to(Section::Dusk);
        assert!(!events_until(&mut arranger, 100.0, &only_the_march).is_empty());
    }
}
