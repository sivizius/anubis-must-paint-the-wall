//! The sound switches as they are remembered: each as `"on"` or `"off"`, under
//! the same names in the browser's `localStorage` and wherever a native version
//! keeps its settings.

/// Where the switches are stored.
pub const MUSIC_STORAGE_KEY: &str = "anubis-must-paint-the-wall.music";
pub const EFFECTS_STORAGE_KEY: &str = "anubis-must-paint-the-wall.effects";
const ON: &str = "on";
const OFF: &str = "off";

/// A stored switch: only `"off"` turns it off, so anything missing or unknown is on.
pub fn parse_switch(saved: Option<&str>) -> bool {
    saved != Some(OFF)
}

/// How a switch is stored.
pub fn switch_value(on: bool) -> &'static str {
    if on { ON } else { OFF }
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
        for on in [false, true] {
            assert_eq!(parse_switch(Some(switch_value(on))), on);
        }
    }
}
