//! Where the sound attaches: the app tells a [`GameAudio`] what happened in
//! each step and how the game stands in each frame, and switches the music and
//! the sound effects on and off.
//!
//! The game plays through [`NativeAudio`] (crate `game-audio-native`); without a
//! sound card it is [`Silent`]. The switches themselves are remembered by the app
//! (see `settings.rs`), which passes them on at the start and on every change.

use game_audio_native::NativeAudio;
use game_core::{Event, Game};

/// The game's sound: music and effects.
pub trait GameAudio {
    /// After every step of the game, with the events of that step (and after a step-less
    /// event, such as a secret found between steps): plays the effects they cause.
    fn on_events(&mut self, events: &[Event], game: &Game);

    /// Once per frame, after the steps: follows the game's state (the music of the time of
    /// day, the purr while Anubis holds the cat, silence while paused, …).
    fn update(&mut self, game: &Game);

    /// Switches the music on or off.
    fn set_music(&mut self, on: bool);

    /// Switches the sound effects on or off.
    fn set_effects(&mut self, on: bool);

    /// The window lost (`false`) or regained (`true`) the focus, or was minimised or shown again;
    /// the game is paused while it is away. Does nothing by default.
    fn set_window_active(&mut self, _active: bool) {}
}

/// No sound at all.
#[derive(Clone, Copy, Debug, Default)]
pub struct Silent;

impl GameAudio for Silent {
    fn on_events(&mut self, _events: &[Event], _game: &Game) {}

    fn update(&mut self, _game: &Game) {}

    fn set_music(&mut self, _on: bool) {}

    fn set_effects(&mut self, _on: bool) {}
}

impl GameAudio for NativeAudio {
    fn on_events(&mut self, events: &[Event], game: &Game) {
        NativeAudio::on_events(self, events, game);
    }

    fn update(&mut self, game: &Game) {
        NativeAudio::update(self, game);
    }

    fn set_music(&mut self, on: bool) {
        NativeAudio::set_music(self, on);
    }

    fn set_effects(&mut self, on: bool) {
        NativeAudio::set_effects(self, on);
    }

    /// No sound while the window is away, like a hidden page in the browser.
    fn set_window_active(&mut self, active: bool) {
        self.set_hidden(!active);
    }
}

/// The native sound, or silence if the system has no sound output.
pub fn open() -> Box<dyn GameAudio> {
    match NativeAudio::new() {
        Some(audio) => Box::new(audio),
        None => {
            eprintln!("No sound output found: the game stays silent.");
            Box::new(Silent)
        }
    }
}
