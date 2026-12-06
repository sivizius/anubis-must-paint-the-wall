//! Remembers the sound switches in `localStorage`, like the paint selection.

use game_render::SoundSwitches;
use web_sys::{Storage, Window};

/// Where the switches are stored, as `"on"` or `"off"`.
pub const MUSIC_STORAGE_KEY: &str = "anubis-must-paint-the-wall.music";
pub const EFFECTS_STORAGE_KEY: &str = "anubis-must-paint-the-wall.effects";
const ON: &str = "on";
const OFF: &str = "off";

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
            let _ = storage.set_item(key, if on { ON } else { OFF });
        }
    }
}

/// A stored switch: only `"off"` turns it off.
fn parse_switch(saved: Option<&str>) -> bool {
    saved != Some(OFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_are_on_unless_turned_off() {
        assert!(parse_switch(None));
        assert!(parse_switch(Some(ON)));
        assert!(parse_switch(Some("nonsense")));
        assert!(!parse_switch(Some(OFF)));
    }
}
