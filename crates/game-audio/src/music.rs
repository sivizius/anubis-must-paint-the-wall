//! When the music's notes are scheduled: a little ahead on the audio clock,
//! so that a late frame doesn't make it stumble, and afresh after the sound
//! was suspended (rather than catching up).

use crate::arrangement::{Arranger, MusicEvent, Scores, Section};
use crate::score::Piece;

/// How far ahead notes are scheduled; frames come far more often.
pub const LOOKAHEAD_SECONDS: f64 = 0.3;
/// The music starts this long after it is asked to, so the first notes are not late.
pub const START_DELAY_SECONDS: f64 = 0.05;
pub const FADE_IN_SECONDS: f64 = 0.4;
/// How long the music fades out when it stops (switched off, or the game ended).
pub const FADE_OUT_SECONDS: f64 = 1.5;

/// The music from one start until it is stopped, as far as it is scheduled.
#[derive(Clone, Debug)]
pub struct MusicSchedule {
    arranger: Arranger,
    events: Vec<MusicEvent>,
    /// The piece that started last.
    piece: Option<Piece>,
}

impl MusicSchedule {
    /// The music of `section`, asked for at `now` on the audio clock.
    pub fn start(now: f64, section: Section) -> Self {
        Self {
            arranger: Arranger::new(section, now + START_DELAY_SECONDS),
            events: Vec::new(),
            piece: None,
        }
    }

    /// What is to be scheduled at `now`, for `section`: everything up to a little ahead.
    pub fn update(&mut self, now: f64, scores: &Scores, section: Section) -> &[MusicEvent] {
        if self.arranger.is_behind(now) {
            // The sound was suspended: start afresh rather than catch up.
            self.arranger = Arranger::new(section, now + START_DELAY_SECONDS);
        }
        self.arranger.change_to(section);
        self.events.clear();
        self.arranger
            .fill(now + LOOKAHEAD_SECONDS, scores, &mut self.events);
        if let Some(piece) = self.events.iter().rev().find_map(|event| match *event {
            MusicEvent::PieceStart { piece, .. } => Some(piece),
            _ => None,
        }) {
            self.piece = Some(piece);
        }
        &self.events
    }

    /// The piece that started last, if any.
    pub fn piece(&self) -> Option<Piece> {
        self.piece
    }

    /// The section playing now.
    pub fn section(&self) -> Section {
        self.arranger.section()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_scheduled_a_little_ahead() {
        let scores = Piece::built_in_scores();
        let mut schedule = MusicSchedule::start(10.0, Section::Day);
        assert_eq!(schedule.piece(), None);
        let events = schedule.update(10.0, &scores, Section::Day).to_vec();
        assert_eq!(
            events.first().map(MusicEvent::time),
            Some(10.0 + START_DELAY_SECONDS)
        );
        assert!(
            events
                .iter()
                .all(|event| event.time() < 10.0 + LOOKAHEAD_SECONDS)
        );
        assert_eq!(schedule.piece(), Some(Piece::DoosYaLellee));
        let next = schedule.update(10.1, &scores, Section::Day);
        assert!(
            next.iter()
                .all(|event| event.time() >= 10.0 + LOOKAHEAD_SECONDS)
        );
    }

    #[test]
    fn after_a_pause_the_music_starts_afresh() {
        let scores = Piece::built_in_scores();
        let mut schedule = MusicSchedule::start(0.0, Section::Day);
        schedule.update(0.0, &scores, Section::Day);
        schedule.update(0.2, &scores, Section::Day);
        let events = schedule.update(60.0, &scores, Section::Dusk);
        assert!(matches!(
            events.first(),
            Some(MusicEvent::PieceStart {
                piece: Piece::AidaTriumphalMarch,
                ..
            })
        ));
        assert_eq!(events[0].time(), 60.0 + START_DELAY_SECONDS);
        assert_eq!(schedule.section(), Section::Dusk);
    }
}
