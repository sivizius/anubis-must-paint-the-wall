//! Sound: background music and sound effects, with the Web Audio API.
//!
//! Browsers only allow sound after the player did something, so the
//! `AudioContext` is created (or resumed) on the first key press, click or
//! touch; only then are the recordings and melodies loaded. Music and effects
//! play on separate buses that the switches (`M`, `N`, the buttons in the left
//! margin, or the gamepad) fade in and out. The sounds follow the core's
//! events and Anubis' state; painting makes no sound. The media controls of
//! the system show the melody playing, and switch the music (see [`media_session`]).
//!
//! The pure parts (melodies, arrangement, cues) are tested without a browser.

mod arrangement;
mod cues;
mod effects;
mod instruments;
mod jingles;
mod library;
mod media_session;
mod music;
mod output;
mod samples;
mod score;
mod settings;

use game_core::{Event, Game};
use game_render::SoundSwitches;
use js_sys::{Array, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Window};

use self::arrangement::Section;
use self::cues::{CueTracker, purr_level};
use self::effects::EffectsPlayer;
use self::library::Library;
use self::media_session::MediaSession;
use self::music::MusicPlayer;
use self::output::{AudioOutput, EFFECTS_VOLUME, MUSIC_VOLUME, respect_the_mute_switch};
use self::score::Piece;
use self::settings::SwitchStorage;
use crate::app::with_app;

/// The most entries the debug log keeps until `anubis.audio()` collects them.
const MAX_LOG_ENTRIES: usize = 1024;

/// Everything that makes sound.
pub struct Audio {
    switches: SoundSwitches,
    storage: SwitchStorage,
    /// The context and its graph, once a gesture allowed sound.
    output: Option<AudioOutput>,
    library: Library,
    music: Option<MusicPlayer>,
    effects: EffectsPlayer,
    cue_tracker: CueTracker,
    /// The system's media controls, and the piece they show.
    media_session: MediaSession,
    last_piece: Option<Piece>,
    /// Whether the page is hidden, or the game paused: the context is then suspended,
    /// so everything, the music included, stops and later continues where it was.
    hidden: bool,
    paused: bool,
    /// What started playing, for the debug API (`anubis.audio()`).
    log: Vec<String>,
}

impl Audio {
    /// Silent until [`Audio::unlock`]; the switches come from storage.
    pub fn new(window: &Window) -> Self {
        let storage = SwitchStorage::open(window);
        Self {
            switches: storage.load(),
            storage,
            output: None,
            library: Library::default(),
            music: None,
            effects: EffectsPlayer::default(),
            cue_tracker: CueTracker::default(),
            media_session: MediaSession::new(window),
            last_piece: None,
            hidden: false,
            paused: false,
            log: Vec::new(),
        }
    }

    pub fn switches(&self) -> SoundSwitches {
        self.switches
    }

    /// Creates or resumes the audio context; call it on a user gesture.
    pub fn unlock(&mut self, window: &Window) {
        if let Some(output) = &self.output {
            if !self.is_quiet() {
                output.resume();
            }
            return;
        }
        respect_the_mute_switch(window);
        let Ok(output) = AudioOutput::new() else {
            return; // no Web Audio: the game stays silent
        };
        output.resume();
        self.library = Library::load(window, &output.context);
        self.output = Some(output);
        self.apply_switches();
        self.record("context-created");
    }

    pub fn toggle_music(&mut self) {
        self.set_music(!self.switches.music);
    }

    /// Switches the music on or off (e.g. from the media controls).
    pub fn set_music(&mut self, on: bool) {
        if self.switches.music != on {
            self.switches.music = on;
            self.switches_changed();
        }
    }

    pub fn toggle_effects(&mut self) {
        self.switches.effects = !self.switches.effects;
        self.switches_changed();
    }

    fn switches_changed(&mut self) {
        self.storage.save(self.switches);
        self.apply_switches();
        let entry = format!(
            "switches: music {}, effects {}",
            on_or_off(self.switches.music),
            on_or_off(self.switches.effects)
        );
        self.record(&entry);
    }

    /// Fades the buses to the switches' volumes; what is switched off stops.
    fn apply_switches(&mut self) {
        let Some(output) = &self.output else {
            return;
        };
        let volume = |on: bool, volume: f32| if on { volume } else { 0.0 };
        output.set_bus_volume(&output.music, volume(self.switches.music, MUSIC_VOLUME));
        output.set_bus_volume(
            &output.effects,
            volume(self.switches.effects, EFFECTS_VOLUME),
        );
        if !self.switches.effects
            && let Some(entry) = self.effects.set_purr(output, &self.library, 0.0)
        {
            self.record(entry);
        }
    }

    /// The page was hidden or shown again: no sound in the background.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
        self.apply_quiet();
    }

    /// Whether the sound has to be silent: the page is hidden, or the game paused.
    fn is_quiet(&self) -> bool {
        self.hidden || self.paused
    }

    /// Suspends the context while quiet, and resumes it afterwards.
    fn apply_quiet(&self) {
        if let Some(output) = &self.output {
            if self.is_quiet() {
                output.suspend();
            } else {
                output.resume();
            }
        }
    }

    /// Plays the effects of one step of the game, with its `events`.
    pub fn after_step(&mut self, game: &Game, events: &[Event]) {
        let cues = self.cue_tracker.cues(events, game.player());
        if !self.switches.effects {
            return;
        }
        let Some(output) = running(&self.output) else {
            return;
        };
        let played: Vec<_> = cues
            .into_iter()
            .filter_map(|cue| self.effects.play(output, &self.library, cue))
            .collect();
        for entry in played {
            self.record(entry);
        }
    }

    /// Keeps the music and the purr going, and the media controls up to date; once per animation frame.
    pub fn update(&mut self, game: &Game) {
        if game.is_paused() != self.paused {
            self.paused = game.is_paused();
            self.apply_quiet();
        }
        self.update_sounds(game);
        self.update_media_controls();
    }

    /// Shows the melody playing (or the last one) in the media controls.
    fn update_media_controls(&mut self) {
        let piece = self.music.as_ref().and_then(MusicPlayer::piece);
        self.last_piece = piece.or(self.last_piece);
        let playing = piece.is_some() && self.switches.music && running(&self.output).is_some();
        self.media_session.show(self.last_piece, playing);
    }

    fn update_sounds(&mut self, game: &Game) {
        let Some(output) = running(&self.output) else {
            return;
        };
        let purr = if self.switches.effects {
            purr_level(game.player(), game.is_over())
        } else {
            0.0
        };
        let purr_entry = self.effects.set_purr(output, &self.library, purr);
        let section = Section::at(game.day_progress());
        let wanted = self.switches.music && !game.is_over();
        let mut entries: Vec<String> = purr_entry.into_iter().map(String::from).collect();
        match (self.music.take(), wanted) {
            (Some(music), false) => {
                music.stop(output);
                entries.push("music-stop".into());
            }
            (Some(mut music), true) => {
                let started = self
                    .library
                    .with_scores(|scores| music.update(output, scores, section));
                if !started.is_empty() {
                    entries.extend(started.iter().map(|piece| {
                        format!("piece: {}, {}", piece.name(), music.section().name())
                    }));
                }
                self.music = Some(music);
            }
            (None, true) if self.library.loaded().1 == Piece::ALL.len() => {
                self.music = MusicPlayer::start(output, section).ok();
                entries.push(format!("music-start: {}", section.name()));
            }
            (None, _) => {}
        }
        for entry in entries {
            self.record(&entry);
        }
    }

    fn record(&mut self, entry: &str) {
        if self.log.len() < MAX_LOG_ENTRIES {
            self.log.push(entry.into());
        }
    }

    /// The state for the debug API, collecting the log:
    /// `{ context, music, effects, section, purring, samplesLoaded, melodiesLoaded, log }`.
    pub fn debug_state(&mut self) -> JsValue {
        let object = Object::new();
        let set = |key: &str, value: JsValue| {
            let _ = Reflect::set(&object, &key.into(), &value);
        };
        let context = self
            .output
            .as_ref()
            .map_or(JsValue::NULL, |output| output.state_name().into());
        let (samples, melodies) = self.library.loaded();
        set("context", context);
        set("music", self.switches.music.into());
        set("effects", self.switches.effects.into());
        set(
            "section",
            self.music
                .as_ref()
                .map_or(JsValue::NULL, |music| music.section().name().into()),
        );
        set("purring", self.effects.is_purring().into());
        set("samplesLoaded", (samples as u32).into());
        set("melodiesLoaded", (melodies as u32).into());
        let log: Array = self.log.drain(..).map(JsValue::from).collect();
        set("log", log.into());
        object.into()
    }
}

/// The output, if sound is allowed and the page is visible.
fn running(output: &Option<AudioOutput>) -> Option<&AudioOutput> {
    output.as_ref().filter(|output| output.is_running())
}

fn on_or_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// Unlocks the sound on every gesture the browser counts for autoplay, and
/// suspends it while the page is hidden.
pub fn listen_for_gestures(window: &Window) {
    for kind in ["pointerdown", "keydown", "touchend"] {
        let gesture_window = window.clone();
        listen(window, kind, move || {
            with_app(|app| app.audio.unlock(&gesture_window));
        });
    }
    if let Some(document) = window.document() {
        let hidden_document: Document = document.clone();
        listen(&document, "visibilitychange", move || {
            with_app(|app| app.audio.set_hidden(hidden_document.hidden()));
        });
    }
}

/// Calls `handler` on every `kind` event of `target`, for as long as the page lives.
fn listen(target: &web_sys::EventTarget, kind: &str, mut handler: impl FnMut() + 'static) {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| handler());
    let _ = target.add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref());
    closure.forget();
}
