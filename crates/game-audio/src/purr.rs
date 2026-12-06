//! The purring loop: when it starts, fades and stops. How loud the cat purrs
//! is decided by [`crate::purr_level`]; this turns the level into changes of
//! the loop that is playing.

/// The purr's volume at full level, within the effects bus.
pub const PURR_VOLUME: f32 = 0.5;
/// How long the purr takes to fade in when it starts.
pub const PURR_FADE_IN: f64 = 0.5;
/// How long it takes to fade to another volume, or out.
pub const PURR_FADE: f64 = 0.3;
/// It stops this long after it faded out.
pub const PURR_STOP_MARGIN: f64 = 0.05;
/// Volumes closer than this count as the same.
const VOLUME_TOLERANCE: f32 = 1e-3;

/// A change of the purring loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PurrChange {
    /// Start the loop, fading in to `volume`.
    Start(f32),
    /// Fade the playing loop to `volume`.
    FadeTo(f32),
    /// Fade the loop out and stop it.
    Stop,
}

/// What has to change for the cat to purr at `level` (0 to 1), if the loop is
/// playing at `playing` (its volume), or not at all (`None`).
pub fn purr_change(playing: Option<f32>, level: f64) -> Option<PurrChange> {
    let volume = PURR_VOLUME * level as f32;
    match (playing, level > 0.0) {
        (Some(current), true) => {
            ((current - volume).abs() > VOLUME_TOLERANCE).then_some(PurrChange::FadeTo(volume))
        }
        (Some(_), false) => Some(PurrChange::Stop),
        (None, true) => Some(PurrChange::Start(volume)),
        (None, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_purr_starts_fades_and_stops() {
        assert_eq!(purr_change(None, 0.0), None);
        assert_eq!(purr_change(None, 1.0), Some(PurrChange::Start(PURR_VOLUME)));
        assert_eq!(purr_change(Some(PURR_VOLUME), 1.0), None, "no change");
        assert_eq!(
            purr_change(Some(PURR_VOLUME), 0.5),
            Some(PurrChange::FadeTo(PURR_VOLUME * 0.5))
        );
        assert_eq!(purr_change(Some(0.3), 0.0), Some(PurrChange::Stop));
    }
}
