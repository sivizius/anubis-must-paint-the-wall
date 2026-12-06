//! Whether haptics (phone vibration and gamepad rumble) are switched on,
//! remembered in `localStorage`. On unless switched off.

use web_sys::{Storage, Window};

/// Where the switch is stored.
pub const HAPTICS_STORAGE_KEY: &str = "anubis-must-paint-the-wall.haptics";
/// The stored value that switches haptics off; anything else (or nothing) leaves them on.
const HAPTICS_OFF: &str = "off";
const HAPTICS_ON: &str = "on";

/// The browser's storage, if it allows any (it throws when disabled by privacy settings).
fn local_storage(window: &Window) -> Option<Storage> {
    window.local_storage().ok().flatten()
}

/// Whether haptics are switched on: they are, unless the stored value is `"off"`.
pub fn haptics_enabled(window: &Window) -> bool {
    let stored = local_storage(window)
        .and_then(|storage| storage.get_item(HAPTICS_STORAGE_KEY).ok().flatten());
    is_enabled(stored.as_deref())
}

/// Remembers whether haptics are switched on, if the browser allows storage.
pub fn save_haptics_enabled(window: &Window, enabled: bool) {
    if let Some(storage) = local_storage(window) {
        let value = if enabled { HAPTICS_ON } else { HAPTICS_OFF };
        // Storage may be full or disabled; the switch just isn't remembered.
        let _ = storage.set_item(HAPTICS_STORAGE_KEY, value);
    }
}

fn is_enabled(stored: Option<&str>) -> bool {
    stored != Some(HAPTICS_OFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_unless_switched_off() {
        assert!(is_enabled(None));
        assert!(is_enabled(Some("on")));
        assert!(is_enabled(Some("something else")));
        assert!(!is_enabled(Some("off")));
    }
}
