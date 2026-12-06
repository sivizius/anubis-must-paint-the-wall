//! Plays the background music: schedules the arrangement's notes (as
//! `game_audio::music` decides) on the audio clock, and keeps the drone going.

use game_audio::music::{FADE_IN_SECONDS, FADE_OUT_SECONDS, MusicSchedule};
use game_audio::{MusicEvent, Piece, Scores, Section};
use wasm_bindgen::prelude::*;
use web_sys::{AudioNode, GainNode};

use super::instruments::{Drone, play};
use super::output::{AudioOutput, ramp_to};

/// The music from one start until it is stopped.
pub struct MusicPlayer {
    schedule: MusicSchedule,
    /// This run's own volume, faded out when it stops; the music bus behind it is the switch.
    level: GainNode,
    drone: Option<Drone>,
}

impl MusicPlayer {
    /// Starts the music of `section`.
    pub fn start(output: &AudioOutput, section: Section) -> Result<Self, JsValue> {
        let now = output.now();
        let level = output.gain(0.0, &output.music)?;
        ramp_to(&level.gain(), 1.0, now, FADE_IN_SECONDS);
        Ok(Self {
            schedule: MusicSchedule::start(now, section),
            level,
            drone: None,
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
        let destination: AudioNode = self.level.clone().into();
        let mut started = Vec::new();
        for event in self.schedule.update(now, scores, section) {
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
                started.push(piece);
            } else {
                let _ = play(output, &destination, event);
            }
        }
        started
    }

    /// The piece that started last, if any.
    pub fn piece(&self) -> Option<Piece> {
        self.schedule.piece()
    }

    /// The section playing now.
    pub fn section(&self) -> Section {
        self.schedule.section()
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
