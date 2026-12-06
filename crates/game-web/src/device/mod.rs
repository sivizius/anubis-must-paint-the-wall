//! Device features: vibration and gamepad rumble for cat logistics, and
//! keeping the screen awake during a game.
//!
//! Haptics are kept for the cat on purpose: a short vibration (and rumble) when
//! Anubis picks it up and when it is back in bed, and a gamepad purr while he
//! carries or pets it; nothing else vibrates. They can be switched off with the
//! key V (see [`haptics_setting`] for the stored switch, which a settings panel
//! can share through [`Devices::set_haptics_enabled`]).
//!
//! Everything is feature-detected and does nothing where the browser lacks it.

pub mod haptics_setting;
mod rumble;
mod vibration;
mod wake_lock;

use game_core::{Event, Game, PlayerState};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, KeyboardEvent, Navigator, Window};

use self::haptics_setting::{haptics_enabled, save_haptics_enabled};
use self::rumble::{Rumble, RumbleSchedule};
use self::vibration::{PICK_UP_PATTERN, PUT_DOWN_PATTERN, Pattern, vibrate};
use self::wake_lock::ScreenWakeLock;
use crate::app::with_app;

/// The key that switches haptics on and off (`KeyboardEvent.code`).
const TOGGLE_HAPTICS_KEY: &str = "KeyV";

/// Vibration, rumble and the screen wake lock of the running game.
pub struct Devices {
    window: Window,
    navigator: Navigator,
    haptics_enabled: bool,
    rumble: Rumble,
    schedule: RumbleSchedule,
    wake_lock: ScreenWakeLock,
    /// Timestamp of the last frame, in milliseconds; events are timed by it.
    last_frame: f64,
}

impl Devices {
    pub fn new(window: &Window) -> Self {
        Self {
            window: window.clone(),
            navigator: window.navigator(),
            haptics_enabled: haptics_enabled(window),
            rumble: Rumble::new(),
            schedule: RumbleSchedule::default(),
            wake_lock: ScreenWakeLock::new(),
            last_frame: 0.0,
        }
    }

    /// Reacts to an event of the game: only the cat's pick-up and return to bed are felt.
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::CatPickedUp => self.feel(PICK_UP_PATTERN),
            Event::CatInBed => self.feel(PUT_DOWN_PATTERN),
            _ => {}
        }
    }

    fn feel(&mut self, pattern: Pattern) {
        if self.haptics_enabled {
            vibrate(&self.navigator, pattern);
            self.schedule.play_pattern(self.last_frame, pattern);
        }
    }

    /// Once per animation frame at timestamp `now` (milliseconds), after the game's steps.
    pub fn frame(&mut self, now: f64, game: &Game) {
        self.last_frame = now;
        let playing = !game.is_over() && !game.is_paused() && !self.is_page_hidden();
        self.wake_lock.set_wanted(&self.navigator, playing);
        self.purr_while(playing && self.haptics_enabled && is_cat_held(game), now);
        if let Some(pulse) = self.schedule.take_due(now) {
            self.rumble.play(&self.navigator, pulse);
        }
    }

    /// Starts purring when `purring` becomes true, and stops the motors at once when it becomes false.
    fn purr_while(&mut self, purring: bool, now: f64) {
        if purring {
            self.schedule.start_purring(now);
        } else if self.schedule.is_purring() {
            self.schedule.stop_purring();
            self.rumble.stop(&self.navigator);
        }
    }

    /// Stops all haptics at once and forgets those still to come (e.g. when the game is paused).
    pub fn stop_haptics(&mut self) {
        self.schedule.clear();
        self.rumble.stop(&self.navigator);
    }

    /// The page was hidden or shown. No frames come while it is hidden, so it is handled here.
    pub fn page_visibility_changed(&mut self) {
        if self.is_page_hidden() {
            self.wake_lock.set_wanted(&self.navigator, false);
            self.stop_haptics();
        }
        // When shown, the next frame requests the lock again and resumes the purr.
    }

    fn is_page_hidden(&self) -> bool {
        self.window
            .document()
            .is_some_and(|document| document.hidden())
    }

    /// Switches haptics on or off, and remembers it.
    pub fn set_haptics_enabled(&mut self, enabled: bool) {
        self.haptics_enabled = enabled;
        save_haptics_enabled(&self.window, enabled);
        if !enabled {
            self.stop_haptics();
        }
    }

    /// Whether vibration and rumble are switched on.
    pub fn haptics_enabled(&self) -> bool {
        self.haptics_enabled
    }

    /// Switches vibration and rumble off, or on again.
    pub fn toggle_haptics(&mut self) {
        self.set_haptics_enabled(!self.haptics_enabled);
    }
}

/// Whether Anubis holds the cat: carrying it, or sitting and petting it.
fn is_cat_held(game: &Game) -> bool {
    matches!(
        game.player().state,
        PlayerState::CarryingCat | PlayerState::PettingCat
    )
}

/// Listens to the page becoming hidden or visible, and to the key that switches haptics.
pub fn listen(window: &Window, document: &Document) {
    listen_to(document, "visibilitychange", |_: web_sys::Event| {
        with_app(|app| app.devices.page_visibility_changed());
    });
    listen_to(window, "keydown", |event: KeyboardEvent| {
        let modified = event.ctrl_key() || event.meta_key() || event.alt_key();
        if event.code() == TOGGLE_HAPTICS_KEY && !event.repeat() && !modified {
            with_app(|app| app.devices.toggle_haptics());
        }
    });
}

/// Calls `handler` on every `kind` event of `target`, for as long as the page lives.
fn listen_to<E: JsCast>(target: &web_sys::EventTarget, kind: &str, handler: impl Fn(E) + 'static) {
    let closure = Closure::<dyn Fn(web_sys::Event)>::new(move |event: web_sys::Event| {
        handler(event.unchecked_into());
    });
    let _ = target.add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref());
    closure.forget();
}
