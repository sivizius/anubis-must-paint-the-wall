//! The end of the signal chain, as in `game_audio::mix`: the reverb, the
//! compressor, and a last safeguard that keeps every sample within full scale.

use game_audio::mix::{REVERB_DECAY_SECONDS, REVERB_SECONDS};

// ---- Reverb -------------------------------------------------------------------------

/// Delays of the comb filters (in milliseconds), different for the two sides.
const COMB_DELAYS_MS: [[f64; 4]; 2] = [[29.7, 37.1, 41.1, 43.7], [30.5, 36.3, 40.3, 44.9]];
/// Delays of the all-pass filters that diffuse the echoes, and their gain.
const ALLPASS_DELAYS_MS: [[f64; 2]; 2] = [[5.0, 1.7], [5.3, 1.9]];
const ALLPASS_GAIN: f32 = 0.5;
/// The browser's convolver scales its impulse response to this energy (its RMS is
/// 0.00125 at 44.1 kHz, over the response's length); the reverb is matched to it.
const CONVOLVER_RMS_AT_44_1_KHZ: f64 = 0.00125;

/// A delay line of fixed length, allocated once.
#[derive(Clone, Debug)]
struct Delay {
    buffer: Vec<f32>,
    position: usize,
}

impl Delay {
    fn new(length: usize) -> Self {
        Self {
            buffer: vec![0.0; length.max(1)],
            position: 0,
        }
    }

    fn read(&self) -> f32 {
        self.buffer[self.position]
    }

    fn write_and_advance(&mut self, value: f32) {
        self.buffer[self.position] = value;
        self.position = (self.position + 1) % self.buffer.len();
    }
}

#[derive(Clone, Debug)]
struct Comb {
    delay: Delay,
    feedback: f32,
}

impl Comb {
    fn process(&mut self, input: f32) -> f32 {
        let output = self.delay.read();
        self.delay.write_and_advance(input + output * self.feedback);
        output
    }
}

#[derive(Clone, Debug)]
struct Allpass {
    delay: Delay,
}

impl Allpass {
    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.delay.read();
        let output = delayed - ALLPASS_GAIN * input;
        self.delay.write_and_advance(input + ALLPASS_GAIN * delayed);
        output
    }
}

/// A small, warm room: Schroeder's comb and all-pass filters, tuned so that the
/// echoes fade like the browser's impulse response (time constant
/// `REVERB_DECAY_SECONDS`), at the same loudness; slightly different on either side.
#[derive(Clone, Debug)]
pub struct Reverb {
    sides: [([Comb; 4], [Allpass; 2]); 2],
    gain: f32,
}

impl Reverb {
    pub fn new(sample_rate: f64) -> Self {
        let samples = |ms: f64| (ms * 0.001 * sample_rate).round() as usize;
        let side = |index: usize| {
            let combs = COMB_DELAYS_MS[index].map(|ms| Comb {
                delay: Delay::new(samples(ms)),
                // Each round trip fades as much as the time constant asks.
                feedback: (-ms * 0.001 / REVERB_DECAY_SECONDS).exp() as f32,
            });
            let allpasses = ALLPASS_DELAYS_MS[index].map(|ms| Allpass {
                delay: Delay::new(samples(ms)),
            });
            (combs, allpasses)
        };
        let mut reverb = Self {
            sides: [side(0), side(1)],
            gain: 1.0,
        };
        reverb.gain = reverb.calibration(sample_rate);
        reverb
    }

    /// The gain that gives the reverb the browser convolver's energy, measured
    /// with an impulse through a copy of it.
    fn calibration(&self, sample_rate: f64) -> f32 {
        let mut copy = self.clone();
        let length = (REVERB_SECONDS * sample_rate) as usize;
        let mut energy = 0.0;
        for index in 0..length {
            let [left, right] = copy.process(if index == 0 { 1.0 } else { 0.0 });
            energy += f64::from(left).powi(2) + f64::from(right).powi(2);
        }
        let rms = CONVOLVER_RMS_AT_44_1_KHZ * 44_100.0 / sample_rate;
        let wanted = rms * rms * length as f64 * 2.0;
        (wanted / energy.max(1e-12)).sqrt() as f32
    }

    /// The reverb of `input`, for the left and the right side.
    pub fn process(&mut self, input: f32) -> [f32; 2] {
        let gain = self.gain;
        self.sides.each_mut().map(|(combs, allpasses)| {
            let mut wet = combs.iter_mut().map(|comb| comb.process(input)).sum();
            for allpass in allpasses.iter_mut() {
                wet = allpass.process(wet);
            }
            wet * gain
        })
    }
}

// ---- Compressor ---------------------------------------------------------------------

/// The defaults of Web Audio's `DynamicsCompressorNode`.
const THRESHOLD_DB: f64 = -24.0;
const KNEE_DB: f64 = 30.0;
const RATIO: f64 = 12.0;
const ATTACK_SECONDS: f64 = 0.003;
const RELEASE_SECONDS: f64 = 0.25;
/// Browsers make up for the compression with this power of the gain lost at full scale.
const MAKEUP_EXPONENT: f64 = 0.6;

fn decibels(linear: f64) -> f64 {
    20.0 * linear.max(1e-12).log10()
}

fn linear(decibels: f64) -> f64 {
    10_f64.powf(decibels / 20.0)
}

/// The compressor's static curve, as in the browsers' (Chromium's) implementation:
/// linear below the threshold, a smooth knee, then the ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Curve {
    linear_threshold: f64,
    knee_threshold: f64,
    knee_threshold_db: f64,
    knee_output_db: f64,
    /// How sharply the knee bends.
    k: f64,
}

impl Curve {
    fn new() -> Self {
        let linear_threshold = linear(THRESHOLD_DB);
        let knee_threshold_db = THRESHOLD_DB + KNEE_DB;
        let mut curve = Self {
            linear_threshold,
            knee_threshold: linear(knee_threshold_db),
            knee_threshold_db,
            knee_output_db: 0.0,
            k: 5.0,
        };
        // The knee bends until its slope at its end is that of the ratio.
        let (mut low, mut high) = (0.1_f64, 10_000.0_f64);
        for _ in 0..15 {
            if curve.slope_at(curve.knee_threshold) < 1.0 / RATIO {
                high = curve.k;
            } else {
                low = curve.k;
            }
            curve.k = (low * high).sqrt();
        }
        curve.knee_output_db = decibels(curve.knee(curve.knee_threshold));
        curve
    }

    fn knee(&self, x: f64) -> f64 {
        if x < self.linear_threshold {
            x
        } else {
            self.linear_threshold + (1.0 - (-self.k * (x - self.linear_threshold)).exp()) / self.k
        }
    }

    /// The slope of the knee at `x`, in decibels per decibel.
    fn slope_at(&self, x: f64) -> f64 {
        if x < self.linear_threshold {
            return 1.0;
        }
        let x2 = x * 1.001;
        (decibels(self.knee(x2)) - decibels(self.knee(x))) / (decibels(x2) - decibels(x))
    }

    /// The output level for input level `x` (both linear).
    fn output(&self, x: f64) -> f64 {
        if x < self.knee_threshold {
            self.knee(x)
        } else {
            linear(self.knee_output_db + (decibels(x) - self.knee_threshold_db) / RATIO)
        }
    }
}

/// A compressor like the browsers' default one, so that many sounds at once stay
/// within range and quiet passages are as loud as in the browser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compressor {
    curve: Curve,
    makeup: f64,
    attack: f64,
    release: f64,
    /// The level the gain follows, rising quickly and falling slowly.
    envelope: f64,
}

impl Compressor {
    pub fn new(sample_rate: f64) -> Self {
        let curve = Curve::new();
        let coefficient = |seconds: f64| 1.0 - (-1.0 / (seconds * sample_rate)).exp();
        Self {
            curve,
            makeup: (1.0 / curve.output(1.0)).powf(MAKEUP_EXPONENT),
            attack: coefficient(ATTACK_SECONDS),
            release: coefficient(RELEASE_SECONDS),
            envelope: 0.0,
        }
    }

    /// The gain for a frame whose loudest side is `peak`.
    pub fn gain(&mut self, peak: f32) -> f32 {
        let level = f64::from(peak.abs());
        let rate = if level > self.envelope {
            self.attack
        } else {
            self.release
        };
        self.envelope += (level - self.envelope) * rate;
        let reduction = if self.envelope > self.curve.linear_threshold {
            self.curve.output(self.envelope) / self.envelope
        } else {
            1.0
        };
        (reduction * self.makeup) as f32
    }
}

// ---- Safeguard ----------------------------------------------------------------------

/// From here on, samples are bent smoothly towards full scale instead of clipping.
const SOFT_FROM: f32 = 0.9;

/// Keeps `sample` within full scale: unchanged below `SOFT_FROM`, then bent so
/// that it never reaches 1.
pub fn soft_limit(sample: f32) -> f32 {
    if !sample.is_finite() {
        return 0.0;
    }
    let size = sample.abs();
    if size <= SOFT_FROM {
        return sample;
    }
    let room = 1.0 - SOFT_FROM;
    let bent = SOFT_FROM + room * ((size - SOFT_FROM) / room).tanh();
    bent.min(0.999).copysign(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    #[test]
    fn the_reverb_fades_like_the_browsers_and_is_as_loud() {
        let mut reverb = Reverb::new(RATE);
        let response: Vec<[f32; 2]> = (0..(2.0 * RATE) as usize)
            .map(|index| reverb.process(if index == 0 { 1.0 } else { 0.0 }))
            .collect();
        let energy = |from: f64, to: f64| -> f64 {
            response[(from * RATE) as usize..(to * RATE) as usize]
                .iter()
                .map(|[left, right]| f64::from(*left).powi(2) + f64::from(*right).powi(2))
                .sum()
        };
        let rms = CONVOLVER_RMS_AT_44_1_KHZ * 44_100.0 / RATE;
        let expected = rms * rms * REVERB_SECONDS * RATE * 2.0;
        assert!((energy(0.0, REVERB_SECONDS) / expected - 1.0).abs() < 1e-3);
        // Energy fades with half the time constant of the amplitude.
        let ratio = energy(0.2, 0.4) / energy(0.4, 0.6);
        let expected_ratio = (0.2 * 2.0 / REVERB_DECAY_SECONDS).exp();
        assert!(
            (ratio / expected_ratio - 1.0).abs() < 0.3,
            "{ratio} instead of {expected_ratio}"
        );
        assert_ne!(response[3000][0], response[3000][1], "wider than mono");
    }

    #[test]
    fn the_compressor_leaves_quiet_sounds_and_tames_loud_ones() {
        let curve = Curve::new();
        assert!(
            (curve.output(0.01) - 0.01).abs() < 1e-12,
            "below the threshold"
        );
        assert!(curve.output(1.0) < 0.5, "full scale is compressed");
        let ratio = curve.output(8.0) / curve.output(4.0);
        assert!(
            (ratio - 2_f64.powf(1.0 / 12.0)).abs() < 1e-9,
            "a ratio of 12: {ratio}"
        );
        assert!(curve.slope_at(curve.knee_threshold) < 0.1);

        let mut compressor = Compressor::new(RATE);
        let quiet = (0..4800).map(|_| compressor.gain(0.01)).last();
        let makeup = compressor.makeup as f32;
        assert!(makeup > 1.5 && makeup < 4.0, "{makeup}");
        assert_eq!(quiet, Some(makeup));
        let loud = (0..4800)
            .map(|_| compressor.gain(1.0))
            .last()
            .unwrap_or(1.0);
        assert!(loud < 1.0, "full scale comes out quieter: {loud}");
    }

    #[test]
    fn the_safeguard_never_reaches_full_scale() {
        assert_eq!(soft_limit(0.5), 0.5);
        assert_eq!(soft_limit(-0.9), -0.9);
        for loud in [0.95_f32, 1.0, 2.0, 100.0, f32::MAX] {
            let limited = soft_limit(loud);
            assert!(limited > 0.9 && limited < 1.0, "{loud}: {limited}");
            assert_eq!(soft_limit(-loud), -limited);
        }
        assert_eq!(soft_limit(f32::NAN), 0.0);
        assert_eq!(soft_limit(f32::INFINITY), 0.0);
        assert!(soft_limit(0.95) < soft_limit(1.0), "still rising");
    }
}
