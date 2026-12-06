//! The game's side of the native sound: follows the game, asks `game-audio`
//! what to play, and sends it to the synthesiser as commands, as `game-web`
//! does with its Web Audio nodes. It runs on the game's thread; the
//! synthesiser runs in the audio callback, and they only share the queue and
//! the clock.

use std::sync::Arc;

use game_audio::effects::{EffectChooser, Playback};
use game_audio::mix::{EFFECTS_VOLUME, MUSIC_VOLUME, NoiseGenerator, bus_volume};
use game_audio::music::MusicSchedule;
use game_audio::purr::{PurrChange, purr_change};
use game_audio::samples::PURR_LOOP_SECONDS;
use game_audio::{Cue, CueTracker, MusicEvent, Piece, Scores, Section, purr_level, section_of};
use game_core::{Event, Game};
use rtrb::Producer;

use crate::synth::{Bus, Clock, Command};

/// The most entries the log keeps until they are taken.
const MAX_LOG_ENTRIES: usize = 1024;

/// What the sound follows of the game, at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Situation {
    pub paused: bool,
    pub over: bool,
    pub section: Section,
    /// How loud the cat purrs, before the switches (see `game_audio::purr_level`).
    pub purr: f64,
}

impl Situation {
    pub fn of(game: &Game) -> Self {
        Self {
            paused: game.is_paused(),
            over: game.is_over(),
            section: section_of(game),
            purr: purr_level(game.player(), game.is_over()),
        }
    }
}

/// A run of the music, from its start until it is stopped.
struct MusicRun {
    id: u32,
    schedule: MusicSchedule,
    drone: Option<u32>,
}

/// Decides what to play, and has the synthesiser play it.
pub struct Director {
    commands: Producer<Command>,
    clock: Arc<Clock>,
    music_on: bool,
    effects_on: bool,
    hidden: bool,
    paused: bool,
    scores: Scores,
    cue_tracker: CueTracker,
    chooser: EffectChooser,
    music: Option<MusicRun>,
    last_piece: Option<Piece>,
    /// The purring loop playing, and its volume.
    purr: Option<(u32, f32)>,
    random: NoiseGenerator,
    next_id: u32,
    /// What started playing, for debugging and the tests.
    log: Vec<String>,
}

impl Director {
    /// Plays through `commands`, on `clock`, with the switches as given.
    pub fn new(
        commands: Producer<Command>,
        clock: Arc<Clock>,
        music_on: bool,
        effects_on: bool,
        seed: u64,
    ) -> Self {
        let mut director = Self {
            commands,
            clock,
            music_on,
            effects_on,
            hidden: false,
            paused: false,
            scores: Piece::built_in_scores(),
            cue_tracker: CueTracker::default(),
            chooser: EffectChooser::default(),
            music: None,
            last_piece: None,
            purr: None,
            random: NoiseGenerator::new(seed),
            next_id: 0,
            log: Vec::new(),
        };
        director.apply_switches();
        director
    }

    pub fn music(&self) -> bool {
        self.music_on
    }

    pub fn effects(&self) -> bool {
        self.effects_on
    }

    /// Switches the music on or off; it fades.
    pub fn set_music(&mut self, on: bool) {
        if self.music_on != on {
            self.music_on = on;
            self.apply_switches();
        }
    }

    /// Switches the sound effects on or off; they fade.
    pub fn set_effects(&mut self, on: bool) {
        if self.effects_on != on {
            self.effects_on = on;
            self.apply_switches();
        }
    }

    /// The window was hidden (e.g. minimised) or shown again: no sound in the background.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
        self.apply_quiet();
    }

    /// The melody playing, or the last one.
    pub fn piece(&self) -> Option<Piece> {
        self.last_piece
    }

    /// The section of the music playing, if any.
    pub fn section(&self) -> Option<Section> {
        self.music.as_ref().map(|music| music.schedule.section())
    }

    /// What started playing since the last call.
    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    /// Plays the effects of one step of the game, with its `events`.
    pub fn on_events(&mut self, events: &[Event], game: &Game) {
        let cues = self.cue_tracker.cues(events, game.player());
        self.play_cues(&cues);
    }

    /// Plays `cues`, if the effects are on and the sound isn't suspended.
    pub fn play_cues(&mut self, cues: &[Cue]) {
        if !self.effects_on || self.is_quiet() {
            return;
        }
        for &cue in cues {
            self.play_cue(cue);
        }
    }

    /// Keeps the music and the purr going; once per frame.
    pub fn update(&mut self, game: &Game) {
        self.update_to(Situation::of(game));
    }

    /// Keeps the music and the purr going, in `situation`.
    pub fn update_to(&mut self, situation: Situation) {
        if situation.paused != self.paused {
            self.paused = situation.paused;
            self.apply_quiet();
        }
        if self.is_quiet() {
            return;
        }
        let purr = if self.effects_on { situation.purr } else { 0.0 };
        self.set_purr(purr);
        let now = self.clock.now();
        let wanted = self.music_on && !situation.over;
        match (self.music.take(), wanted) {
            (Some(music), false) => {
                self.stop_music(music, now);
                self.record("music-stop".into());
            }
            (Some(mut music), true) => {
                self.schedule(&mut music, now, situation.section);
                self.music = Some(music);
            }
            (None, true) => {
                let id = self.new_id();
                self.send(Command::StartRun { run: id, now });
                let mut music = MusicRun {
                    id,
                    schedule: MusicSchedule::start(now, situation.section),
                    drone: None,
                };
                self.record(format!("music-start: {}", situation.section.name()));
                self.schedule(&mut music, now, situation.section);
                self.music = Some(music);
            }
            (None, false) => {}
        }
    }

    fn schedule(&mut self, music: &mut MusicRun, now: f64, section: Section) {
        let events = music.schedule.update(now, &self.scores, section).to_vec();
        for event in events {
            if let MusicEvent::PieceStart {
                time,
                piece,
                root,
                dark,
            } = event
            {
                if let Some(drone) = music.drone {
                    self.send(Command::StopDrone { drone, now, time });
                }
                let drone = self.new_id();
                self.send(Command::StartDrone {
                    run: music.id,
                    drone,
                    time,
                    root,
                    dark,
                });
                music.drone = Some(drone);
                self.last_piece = Some(piece);
                let section = music.schedule.section().name();
                self.record(format!("piece: {}, {section}", piece.name()));
            } else {
                self.send(Command::Play {
                    event,
                    run: Some(music.id),
                });
            }
        }
    }

    /// Fades the music out; the notes already scheduled fade with it.
    fn stop_music(&mut self, music: MusicRun, now: f64) {
        self.send(Command::StopRun { run: music.id, now });
        if let Some(drone) = music.drone {
            self.send(Command::StopDrone {
                drone,
                now,
                time: now + game_audio::music::FADE_OUT_SECONDS,
            });
        }
    }

    fn play_cue(&mut self, cue: Cue) {
        let now = self.clock.now();
        let random = &mut self.random;
        let Some(effect) = self
            .chooser
            .choose(cue, now, &self.scores, &mut || random.uniform())
        else {
            return;
        };
        match effect.playback {
            Playback::Sample {
                sample,
                volume,
                rate,
            } => self.send(Command::Recording {
                sample,
                volume,
                rate,
                time: now,
            }),
            Playback::Footstep { sample, rate } => self.send(Command::Footstep {
                sample,
                rate,
                time: now,
            }),
            Playback::Jingle(events) => {
                for event in events {
                    self.send(Command::Play { event, run: None });
                }
            }
        }
        self.chooser.played(cue, now);
        self.record(effect.name.into());
    }

    fn set_purr(&mut self, level: f64) {
        let now = self.clock.now();
        match purr_change(self.purr.map(|(_, volume)| volume), level) {
            Some(PurrChange::Start(volume)) => {
                let purr = self.new_id();
                // Somewhere in the loop, so that it doesn't always begin the same way.
                let offset = self.random.uniform() * PURR_LOOP_SECONDS;
                self.send(Command::StartPurr {
                    purr,
                    offset,
                    volume,
                    now,
                });
                self.purr = Some((purr, volume));
                self.record("purr-start".into());
            }
            Some(PurrChange::FadeTo(volume)) => {
                if let Some((purr, _)) = self.purr {
                    self.send(Command::FadePurr { purr, volume, now });
                    self.purr = Some((purr, volume));
                }
            }
            Some(PurrChange::Stop) => {
                if let Some((purr, _)) = self.purr.take() {
                    self.send(Command::StopPurr { purr, now });
                    self.record("purr-stop".into());
                }
            }
            None => {}
        }
    }

    /// Fades the buses to the switches' volumes; the purr stops with the effects.
    fn apply_switches(&mut self) {
        let now = self.clock.now();
        self.send(Command::BusVolume {
            bus: Bus::Music,
            volume: bus_volume(self.music_on, MUSIC_VOLUME),
            now,
        });
        self.send(Command::BusVolume {
            bus: Bus::Effects,
            volume: bus_volume(self.effects_on, EFFECTS_VOLUME),
            now,
        });
        if !self.effects_on {
            self.set_purr(0.0);
        }
        let on_or_off = |on| if on { "on" } else { "off" };
        self.record(format!(
            "switches: music {}, effects {}",
            on_or_off(self.music_on),
            on_or_off(self.effects_on)
        ));
    }

    fn is_quiet(&self) -> bool {
        self.hidden || self.paused
    }

    /// Suspends the sound while quiet (it continues where it was), and resumes it afterwards.
    fn apply_quiet(&self) {
        self.clock.set_suspended(self.is_quiet());
    }

    fn new_id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        self.next_id
    }

    /// Sends `command`; if the queue is full (the callback stalled), it is dropped.
    fn send(&mut self, command: Command) {
        let _ = self.commands.push(command);
    }

    fn record(&mut self, entry: String) {
        if self.log.len() < MAX_LOG_ENTRIES {
            self.log.push(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::{Outcome, Player, PlayerState};
    use rtrb::{Consumer, RingBuffer};

    fn director() -> (Director, Consumer<Command>, Arc<Clock>) {
        let clock = Arc::new(Clock::new(48_000));
        let (producer, consumer) = RingBuffer::new(4096);
        let director = Director::new(producer, Arc::clone(&clock), true, true, 1);
        (director, consumer, clock)
    }

    fn drain(consumer: &mut Consumer<Command>) -> Vec<Command> {
        std::iter::from_fn(|| consumer.pop().ok()).collect()
    }

    fn day(purr: f64) -> Situation {
        Situation {
            paused: false,
            over: false,
            section: Section::Day,
            purr,
        }
    }

    #[test]
    fn the_switches_fade_the_buses() {
        let (mut director, mut commands, _) = director();
        assert_eq!(
            drain(&mut commands),
            [
                Command::BusVolume {
                    bus: Bus::Music,
                    volume: MUSIC_VOLUME,
                    now: 0.0
                },
                Command::BusVolume {
                    bus: Bus::Effects,
                    volume: EFFECTS_VOLUME,
                    now: 0.0
                }
            ]
        );
        director.set_music(false);
        director.set_music(false);
        let commands = drain(&mut commands);
        assert_eq!(commands.len(), 2, "once");
        assert!(commands.contains(&Command::BusVolume {
            bus: Bus::Music,
            volume: 0.0,
            now: 0.0
        }));
        assert!(!director.music() && director.effects());
        assert_eq!(director.take_log().len(), 2);
    }

    #[test]
    fn the_music_starts_and_follows_the_day() {
        let (mut director, mut commands, _) = director();
        director.update_to(day(0.0));
        let sent = drain(&mut commands);
        assert!(sent.contains(&Command::StartRun { run: 1, now: 0.0 }));
        assert!(
            sent.iter()
                .any(|command| matches!(command, Command::StartDrone { run: 1, .. }))
        );
        assert!(sent.iter().any(|command| matches!(
            command,
            Command::Play {
                run: Some(1),
                event: MusicEvent::Note { .. }
            }
        )));
        assert_eq!(director.piece(), Some(Piece::DoosYaLellee));
        assert_eq!(director.section(), Some(Section::Day));
        let log = director.take_log();
        assert!(log.contains(&"music-start: day".to_string()), "{log:?}");
    }

    #[test]
    fn the_music_fades_when_the_game_is_over_or_switched_off() {
        let (mut director, mut commands, _) = director();
        director.update_to(day(0.0));
        drain(&mut commands);
        director.update_to(Situation {
            over: true,
            ..day(0.0)
        });
        let sent = drain(&mut commands);
        assert!(sent.contains(&Command::StopRun { run: 1, now: 0.0 }));
        assert!(
            sent.iter()
                .any(|command| matches!(command, Command::StopDrone { .. }))
        );
        assert_eq!(director.section(), None);
        director.set_music(false);
        director.update_to(day(0.0));
        assert!(
            !drain(&mut commands)
                .iter()
                .any(|command| matches!(command, Command::StartRun { .. }))
        );
    }

    #[test]
    fn pausing_suspends_the_sound() {
        let (mut director, mut commands, clock) = director();
        director.update_to(Situation {
            paused: true,
            ..day(0.0)
        });
        assert!(clock.is_suspended());
        drain(&mut commands);
        director.play_cues(&[Cue::Meow]);
        assert!(drain(&mut commands).is_empty(), "no effects while paused");
        director.update_to(day(0.0));
        assert!(!clock.is_suspended());
        director.set_hidden(true);
        assert!(clock.is_suspended());
        director.set_hidden(false);
        assert!(!clock.is_suspended());
    }

    #[test]
    fn cues_play_recordings_and_tunes() {
        let (mut director, mut commands, _) = director();
        drain(&mut commands);
        director.play_cues(&[Cue::Meow, Cue::Footstep, Cue::Victory]);
        let sent = drain(&mut commands);
        assert!(matches!(sent[0], Command::Recording { volume, .. } if volume == 0.7));
        assert!(matches!(sent[1], Command::Footstep { .. }));
        assert!(
            sent[2..]
                .iter()
                .all(|command| matches!(command, Command::Play { run: None, .. }))
        );
        director.play_cues(&[Cue::Meow]);
        assert!(drain(&mut commands).is_empty(), "not again so soon");
        director.set_effects(false);
        drain(&mut commands);
        director.play_cues(&[Cue::Footstep]);
        assert!(drain(&mut commands).is_empty(), "switched off");
    }

    #[test]
    fn events_of_the_game_become_cues() {
        let (mut director, mut commands, _) = director();
        let game = Game::new(3);
        drain(&mut commands);
        director.on_events(&[Event::GameOver(Outcome::Night)], &game);
        let sent = drain(&mut commands);
        assert!(!sent.is_empty(), "the losing phrase");
        assert_eq!(
            director.take_log().last().map(String::as_str),
            Some("losing-phrase")
        );
        director.update(&game);
        assert!(director.section().is_some());
    }

    #[test]
    fn the_cat_purrs_while_carried_and_petted() {
        let (mut director, mut commands, _) = director();
        let mut player = Player::new();
        player.state = PlayerState::CarryingCat;
        let carried = purr_level(&player, false);
        director.set_music(false);
        drain(&mut commands);
        director.update_to(day(carried));
        let sent = drain(&mut commands);
        assert!(
            matches!(sent[..], [Command::StartPurr { purr: 1, .. }]),
            "{sent:?}"
        );
        director.update_to(day(1.0));
        assert!(matches!(
            drain(&mut commands)[..],
            [Command::FadePurr { purr: 1, .. }]
        ));
        director.set_effects(false);
        let sent = drain(&mut commands);
        assert!(sent.contains(&Command::StopPurr { purr: 1, now: 0.0 }));
        director.update_to(day(1.0));
        assert!(drain(&mut commands).is_empty(), "not with the effects off");
    }
}
