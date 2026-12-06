//! Remembers the sound switches in `localStorage`, like the paint selection.

use game_audio::switches::{EFFECTS_STORAGE_KEY, MUSIC_STORAGE_KEY, parse_switch, switch_value};
use game_render::SoundSwitches;
use web_sys::{Storage, Window};

/// The browser's storage for the switches, if it allows any.
pub struct SwitchStorage {
    storage: Option<Storage>,
}

impl SwitchStorage {
    pub fn open(window: &Window) -> Self {
        Self {
            // Throws when storage is disabled, e.g. by privacy settings.
            storage: window.local_storage().ok().flatten(),
        }
    }

    /// The saved sound switches; anything missing or unknown is on. (Vibration is
    /// saved by the device module; the app fills it in for drawing.)
    pub fn load(&self) -> SoundSwitches {
        SoundSwitches {
            music: self.is_on(MUSIC_STORAGE_KEY),
            effects: self.is_on(EFFECTS_STORAGE_KEY),
            ..SoundSwitches::default()
        }
    }

    pub fn save(&self, switches: SoundSwitches) {
        self.set(MUSIC_STORAGE_KEY, switches.music);
        self.set(EFFECTS_STORAGE_KEY, switches.effects);
    }

    fn is_on(&self, key: &str) -> bool {
        let saved = self
            .storage
            .as_ref()
            .and_then(|storage| storage.get_item(key).ok().flatten());
        parse_switch(saved.as_deref())
    }

    fn set(&self, key: &str, on: bool) {
        if let Some(storage) = &self.storage {
            // Storage may be full or disabled; the switch just isn't remembered.
            let _ = storage.set_item(key, switch_value(on));
        }
    }
}
