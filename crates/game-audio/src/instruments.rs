//! The sound of the synthesised instruments, in the spirit of ancient Egyptian
//! music: a plucked oud (or lyre), a reed flute (ney), a horn, a frame drum,
//! and a drone. Both players build them from these numbers: the browser from
//! Web Audio nodes, the native version in its own synthesiser.
//!
//! Levels are linear gains, times in seconds, frequencies in hertz, detuning in
//! cents. Filters are biquads as in Web Audio: the quality of a low-pass is in
//! decibels, that of a band-pass a plain factor.

// ---- Oud ----------------------------------------------------------------------------

/// Two strings, a sawtooth and a triangle a little out of tune, as on a double-strung oud.
pub const OUD_LEVEL: f32 = 0.32;
pub const OUD_ATTACK: f64 = 0.004;
/// The pluck rings for 60 % of the note, within these limits (time constant).
pub const OUD_DECAY_SHARE: f64 = 0.6;
pub const OUD_SHORTEST_DECAY: f64 = 0.12;
pub const OUD_LONGEST_DECAY: f64 = 0.45;
/// The string is damped this quickly at the end of the note.
pub const OUD_DAMPING: f64 = 0.08;
/// The brightness of the pluck, a multiple of the note's frequency, fading to `OUD_BODY`.
pub const OUD_BRIGHTNESS: f64 = 8.0;
pub const OUD_BODY: f64 = 2.5;
pub const OUD_BRIGHTNESS_DECAY: f64 = 0.12;
pub const OUD_FILTER_Q: f32 = 3.0;
pub const OUD_SECOND_STRING_CENTS: f32 = 7.0;

/// How long the pluck of a note of `duration` rings (its time constant).
pub fn oud_decay(duration: f64) -> f64 {
    (duration * OUD_DECAY_SHARE).clamp(OUD_SHORTEST_DECAY, OUD_LONGEST_DECAY)
}

// ---- Ney ----------------------------------------------------------------------------

/// A triangle with a quiet sine an octave above, through a low-pass, with vibrato.
pub const NEY_LEVEL: f32 = 0.24;
pub const NEY_ATTACK: f64 = 0.07;
pub const NEY_RELEASE: f64 = 0.12;
pub const NEY_CUTOFF: f32 = 2600.0;
pub const NEY_FILTER_Q: f32 = 0.7;
pub const NEY_OVERTONE_LEVEL: f32 = 0.12;
/// The breath at the start of a note: band-passed noise.
pub const NEY_BREATH_LEVEL: f32 = 0.05;
pub const NEY_BREATH_ATTACK: f64 = 0.01;
pub const NEY_BREATH_SECONDS: f64 = 0.09;
pub const NEY_BREATH_FREQUENCY: f32 = 1800.0;
pub const NEY_BREATH_Q: f32 = 0.8;
pub const VIBRATO_RATE: f64 = 5.2;
pub const NEY_VIBRATO_CENTS: f32 = 9.0;

// ---- Horn ---------------------------------------------------------------------------

/// A sawtooth and a quieter square, through a low-pass that opens with each note.
pub const HORN_LEVEL: f32 = 0.2;
pub const HORN_ATTACK: f64 = 0.035;
pub const HORN_RELEASE: f64 = 0.1;
/// The horn opens up (brightens) at the start of each note, as multiples of its frequency.
pub const HORN_CLOSED: f64 = 1.5;
pub const HORN_OPEN: f64 = 6.0;
pub const HORN_SUSTAIN: f64 = 4.0;
pub const HORN_CLOSING: f64 = 0.1;
pub const HORN_FILTER_Q: f32 = 1.2;
pub const HORN_REED_LEVEL: f32 = 0.35;
pub const HORN_REED_CENTS: f32 = -6.0;
pub const HORN_VIBRATO_CENTS: f32 = 5.0;

/// Held notes (ney and horn) sound on this long after their release, then stop.
pub const HELD_NOTE_TAIL: f64 = 0.02;

// ---- Frame drum ---------------------------------------------------------------------

/// The dum: a low thump whose pitch drops, with a little slap of the skin.
pub const DUM_LEVEL: f32 = 0.7;
pub const DUM_ATTACK: f64 = 0.003;
pub const DUM_FROM_HZ: f32 = 120.0;
pub const DUM_TO_HZ: f32 = 52.0;
pub const DUM_PITCH_DROP: f64 = 0.12;
pub const DUM_DECAY: f64 = 0.09;
/// The thump stops after this many time constants.
pub const DUM_LENGTH_IN_DECAYS: f64 = 6.0;
pub const DUM_SLAP_LEVEL: f32 = 0.15;
pub const DUM_SLAP_ATTACK: f64 = 0.002;
pub const DUM_SLAP_DECAY: f64 = 0.015;
pub const DUM_SLAP_CUTOFF: f32 = 500.0;
pub const DUM_SLAP_Q: f32 = 0.7;
pub const DUM_SLAP_SECONDS: f64 = 0.06;
/// The tak: a short, bright click at the rim, with the ring of the frame.
pub const TAK_LEVEL: f32 = 0.45;
pub const TAK_ATTACK: f64 = 0.001;
pub const TAK_FREQUENCY: f32 = 2800.0;
pub const TAK_Q: f32 = 1.5;
pub const TAK_DECAY: f64 = 0.022;
/// The click's noise lasts this many time constants.
pub const TAK_LENGTH_IN_DECAYS: f64 = 6.0;
pub const TAK_RING_HZ: f64 = 640.0;
pub const TAK_RING_LEVEL: f32 = 0.12;
pub const TAK_RING_DECAY: f64 = 0.03;
pub const TAK_RING_SECONDS: f64 = 0.2;

// ---- Drone --------------------------------------------------------------------------

/// Sawtooths on the root, the fifth and the octave, through a low-pass.
pub const DRONE_LEVEL: f32 = 0.09;
pub const DRONE_FADE_IN: f64 = 1.5;
pub const DRONE_FADE_OUT: f64 = 1.2;
/// The drone's brightness: warm by day, darker after sunset.
pub const DRONE_CUTOFF: f32 = 750.0;
pub const DARK_DRONE_CUTOFF: f32 = 380.0;
pub const DRONE_FILTER_Q: f32 = 0.8;
/// Intervals above the root: the fifth and the octave; the dark drone adds the octave below.
pub const DRONE_INTERVALS: [f64; 3] = [0.0, 7.0, 12.0];
pub const DARK_DRONE_INTERVAL: f64 = -12.0;
/// After sunset, the drone swells slowly.
pub const DARK_SWELL_RATE: f64 = 0.3;
pub const DARK_SWELL_DEPTH: f32 = 0.04;

/// How far the drone's `index`-th oscillator is out of tune, so that they beat gently.
pub fn drone_detune(index: usize) -> f32 {
    index as f32 * 3.0 - 4.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_notes_ring_shorter() {
        assert_eq!(oud_decay(0.1), OUD_SHORTEST_DECAY);
        assert!((oud_decay(0.5) - 0.3).abs() < 1e-12);
        assert_eq!(oud_decay(4.0), OUD_LONGEST_DECAY);
    }

    #[test]
    fn the_drone_beats_gently() {
        let detunes: Vec<_> = (0..4).map(drone_detune).collect();
        assert_eq!(detunes, [-4.0, -1.0, 2.0, 5.0]);
    }
}
