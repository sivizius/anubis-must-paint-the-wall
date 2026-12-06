//! The mix: a bus for the music and one for the sound effects (each with its
//! own volume, for the switches), a little reverb for both, and a compressor
//! so that many sounds at once don't clip.
//!
//! ```text
//! music ───┬──────────────────► master ─► compressor ─► speakers
//! effects ─┼──────────────────►   ▲
//!          └─► reverb sends ─► reverb
//! ```

/// Volumes of the buses when switched on, and of everything together.
pub const MASTER_VOLUME: f32 = 0.8;
pub const MUSIC_VOLUME: f32 = 0.45;
pub const EFFECTS_VOLUME: f32 = 0.9;
/// How much of each bus goes into the reverb.
pub const MUSIC_REVERB_SEND: f32 = 0.3;
pub const EFFECTS_REVERB_SEND: f32 = 0.15;
/// The reverb: a small, warm room, whose echoes fade with this time constant.
pub const REVERB_SECONDS: f64 = 1.4;
pub const REVERB_DECAY_SECONDS: f64 = 0.35;
/// White noise for the drums and the ney's breath.
pub const NOISE_SECONDS: f64 = 1.0;
/// How long volume changes take, so that nothing clicks.
pub const BUS_RAMP_SECONDS: f64 = 0.25;

/// The volume of a bus that is switched `on` (or not), at `volume` when on.
pub fn bus_volume(on: bool, volume: f32) -> f32 {
    if on { volume } else { 0.0 }
}

/// White noise from xorshift64, in -1 to 1.
#[derive(Clone, Debug)]
pub struct NoiseGenerator(u64);

impl NoiseGenerator {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    #[allow(clippy::should_implement_trait)] // never ends, unlike an iterator
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
    }

    /// A number from 0 to 1, e.g. for random choices.
    pub fn uniform(&mut self) -> f64 {
        (self.next() + 1.0) * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_stays_within_full_scale_and_averages_out() {
        let mut noise = NoiseGenerator::new(7);
        let samples: Vec<f64> = (0..10_000).map(|_| noise.next()).collect();
        assert!(samples.iter().all(|sample| (-1.0..1.0).contains(sample)));
        let mean = samples.iter().sum::<f64>() / samples.len() as f64;
        assert!(mean.abs() < 0.05);
        assert!(samples.iter().any(|&sample| sample > 0.9));
        assert!((0..100).all(|_| (0.0..1.0).contains(&noise.uniform())));
    }

    #[test]
    fn a_bus_switched_off_is_silent() {
        assert_eq!(bus_volume(true, MUSIC_VOLUME), MUSIC_VOLUME);
        assert_eq!(bus_volume(false, MUSIC_VOLUME), 0.0);
    }
}
