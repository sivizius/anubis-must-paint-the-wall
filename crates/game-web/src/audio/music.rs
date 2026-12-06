//! Plays the background music: schedules the arrangement's notes a little
//! ahead on the audio clock (so that a late animation frame doesn't make it
//! stumble), and keeps the drone going.

use wasm_bindgen::prelude::*;
use web_sys::{AudioNode, GainNode};

use super::arrangement::{Arranger, MusicEvent, Scores, Section};
use super::instruments::{Drone, play};
use super::output::{AudioOutput, ramp_to};
use super::score::Piece;

/// How far ahead notes are scheduled; animation frames come far more often.
const LOOKAHEAD_SECONDS: f64 = 0.3;
/// The music starts this long after it is asked to, so the first notes are not late.
const START_DELAY_SECONDS: f64 = 0.05;
const FADE_IN_SECONDS: f64 = 0.4;
/// How long the music fades out when it stops (switched off, or the game ended).
pub const FADE_OUT_SECONDS: f64 = 1.5;

/// The music from one start until it is stopped.
pub struct MusicPlayer {
    arranger: Arranger,
    /// This run's own volume, faded out when it stops; the music bus behind it is the switch.
    level: GainNode,
    drone: Option<Drone>,
    events: Vec<MusicEvent>,
    /// The piece that started last.
    piece: Option<Piece>,
}

impl MusicPlayer {
    /// Starts the music of `section`.
    pub fn start(output: &AudioOutput, section: Section) -> Result<Self, JsValue> {
        let now = output.now();
        let level = output.gain(0.0, &output.music)?;
        ramp_to(&level.gain(), 1.0, now, FADE_IN_SECONDS);
        Ok(Self {
            arranger: Arranger::new(section, now + START_DELAY_SECONDS),
            level,
            drone: None,
            events: Vec::new(),
            piece: None,
        })
    }

    /// Schedules what comes next, in `section`; returns the pieces that started.
    pub fn update(
        &mut self,
        output: &AudioOutput,
        scores: &Scores,
        section: Section,
    ) -> Vec<Piece> {
        let now = output.now();
        if self.arranger.is_behind(now) {
            // The page was in the background: start afresh rather than catch up.
            self.arranger = Arranger::new(section, now + START_DELAY_SECONDS);
        }
        self.arranger.change_to(section);
        self.events.clear();
        self.arranger
            .fill(now + LOOKAHEAD_SECONDS, scores, &mut self.events);
        let destination: AudioNode = self.level.clone().into();
        let mut started = Vec::new();
        for event in &self.events {
            if let MusicEvent::PieceStart {
                time,
                piece,
                root,
                dark,
            } = *event
            {
                if let Some(drone) = &self.drone {
                    drone.stop(now, time);
                }
                self.drone = Drone::start(output, &destination, time, root, dark).ok();
                self.piece = Some(piece);
                started.push(piece);
            } else {
                let _ = play(output, &destination, event);
            }
        }
        started
    }

    /// The piece that started last, if any.
    pub fn piece(&self) -> Option<Piece> {
        self.piece
    }

    /// The section playing now.
    pub fn section(&self) -> Section {
        self.arranger.section()
    }

    /// Fades the music out; the notes already scheduled fade with it.
    pub fn stop(self, output: &AudioOutput) {
        let now = output.now();
        ramp_to(&self.level.gain(), 0.0, now, FADE_OUT_SECONDS);
        if let Some(drone) = &self.drone {
            drone.stop(now, now + FADE_OUT_SECONDS);
        }
    }
}
