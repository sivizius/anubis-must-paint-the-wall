//! The building blocks of the synthesiser, as in Web Audio: oscillators,
//! biquad filters and white noise.

use core::f64::consts::TAU;

use game_audio::mix::NoiseGenerator;

/// The shape of an oscillator's wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Triangle,
    Sawtooth,
    Square,
}

/// An oscillator, band-limited (with PolyBLEP) where its wave has jumps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oscillator {
    wave: Wave,
    /// Where in its cycle it is, from 0 to 1.
    phase: f64,
}

impl Oscillator {
    /// Starts at the beginning of the cycle, like Web Audio's: a sine starts at 0.
    pub const fn new(wave: Wave) -> Self {
        Self { wave, phase: 0.0 }
    }

    /// The next sample at `frequency` (hertz), for `sample_rate`.
    pub fn next(&mut self, frequency: f64, sample_rate: f64) -> f32 {
        let step = (frequency / sample_rate).clamp(0.0, 0.5);
        let phase = self.phase;
        let value = match self.wave {
            Wave::Sine => (phase * TAU).sin(),
            // From 0 up to 1 at a quarter, down to -1 at three quarters, as in Web Audio.
            Wave::Triangle => {
                if phase < 0.25 {
                    4.0 * phase
                } else if phase < 0.75 {
                    2.0 - 4.0 * phase
                } else {
                    4.0 * phase - 4.0
                }
            }
            // Rises from 0 to 1, jumps to -1 half-way, rises to 0.
            Wave::Sawtooth => {
                let shifted = (phase + 0.5).fract();
                2.0 * shifted - 1.0 - poly_blep(shifted, step)
            }
            Wave::Square => {
                let square = if phase < 0.5 { 1.0 } else { -1.0 };
                square + poly_blep(phase, step) - poly_blep((phase + 0.5).fract(), step)
            }
        };
        self.phase = (phase + step).fract();
        value as f32
    }
}

/// The correction that smooths a jump at phase 0 over one sample on either side.
fn poly_blep(phase: f64, step: f64) -> f64 {
    if step <= 0.0 {
        0.0
    } else if phase < step {
        let t = phase / step;
        t + t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// The frequency of `frequency` detuned by `cents`.
pub fn detuned(frequency: f64, cents: f64) -> f64 {
    frequency * (cents / 1200.0).exp2()
}

/// The kinds of filter the instruments use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    /// The quality is a resonance in decibels, as in Web Audio.
    Lowpass,
    /// The quality is the plain factor Q.
    Bandpass,
}

/// A biquad filter with the coefficients of Web Audio's `BiquadFilterNode`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biquad {
    kind: FilterKind,
    quality: f64,
    /// The frequency the coefficients were computed for.
    frequency: f64,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    pub fn new(kind: FilterKind, frequency: f64, quality: f32, sample_rate: f64) -> Self {
        let mut filter = Self {
            kind,
            quality: f64::from(quality),
            frequency: f64::NAN,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        filter.set_frequency(frequency, sample_rate);
        filter
    }

    /// Moves the filter to `frequency`; cheap if it didn't change.
    pub fn set_frequency(&mut self, frequency: f64, sample_rate: f64) {
        let nyquist = sample_rate * 0.5;
        let frequency = frequency.clamp(10.0, nyquist * 0.99);
        if frequency == self.frequency {
            return;
        }
        self.frequency = frequency;
        let omega = TAU * frequency / sample_rate;
        let (sin, cos) = omega.sin_cos();
        let (b0, b1, b2, alpha) = match self.kind {
            FilterKind::Lowpass => {
                let alpha = sin / (2.0 * 10_f64.powf(self.quality / 20.0));
                let b1 = 1.0 - cos;
                (b1 * 0.5, b1, b1 * 0.5, alpha)
            }
            FilterKind::Bandpass => {
                let alpha = sin / (2.0 * self.quality.max(1e-4));
                (alpha, 0.0, -alpha, alpha)
            }
        };
        let a0 = 1.0 + alpha;
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let x = f64::from(input);
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        // Denormals would slow the callback down as the filter rings out.
        self.y1 = if y.abs() < 1e-20 { 0.0 } else { y };
        y as f32
    }
}

/// A second of white noise, as the browser version makes it, read from random places.
#[derive(Clone, Debug)]
pub struct Noise {
    samples: Vec<f32>,
}

/// The seed of the browser version's noise (one channel).
const NOISE_SEED: u64 = 0x9e37_79b9;

impl Noise {
    pub fn new(seconds: f64, sample_rate: f64) -> Self {
        let mut generator = NoiseGenerator::new(NOISE_SEED);
        let length = (seconds * sample_rate) as usize;
        Self {
            samples: (0..length).map(|_| generator.next() as f32).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The sample at `index`, wrapping around.
    pub fn at(&self, index: usize) -> f32 {
        if self.samples.is_empty() {
            0.0
        } else {
            self.samples[index % self.samples.len()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    /// How often the signal crosses zero upwards.
    fn upward_crossings(samples: &[f32]) -> usize {
        samples
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count()
    }

    fn render(wave: Wave, frequency: f64, seconds: f64) -> Vec<f32> {
        let mut oscillator = Oscillator::new(wave);
        (0..(seconds * RATE) as usize)
            .map(|_| oscillator.next(frequency, RATE))
            .collect()
    }

    fn rms(samples: &[f32]) -> f64 {
        let sum: f64 = samples.iter().map(|&s| f64::from(s).powi(2)).sum();
        (sum / samples.len() as f64).sqrt()
    }

    #[test]
    fn every_wave_has_the_frequency_it_plays() {
        for wave in [Wave::Sine, Wave::Triangle, Wave::Sawtooth, Wave::Square] {
            let samples = render(wave, 440.0, 1.0);
            let crossings = upward_crossings(&samples);
            assert!((439..=441).contains(&crossings), "{wave:?}: {crossings}");
            assert!(samples.iter().all(|s| s.abs() <= 1.1), "{wave:?}");
        }
        let detuned_a = detuned(440.0, 1200.0);
        assert!((detuned_a - 880.0).abs() < 1e-9);
        let samples = render(Wave::Sine, detuned(440.0, 7.0), 10.0);
        // 441.78 Hz.
        assert_eq!(upward_crossings(&samples), 4417, "seven cents sharp");
    }

    #[test]
    fn waves_start_at_the_beginning_of_their_cycle() {
        let mut sine = Oscillator::new(Wave::Sine);
        assert_eq!(sine.next(100.0, RATE), 0.0);
        let mut triangle = Oscillator::new(Wave::Triangle);
        assert_eq!(triangle.next(100.0, RATE), 0.0);
        assert!(triangle.next(100.0, RATE) > 0.0, "rising");
    }

    #[test]
    fn a_low_pass_lets_the_low_through_and_holds_the_high_back() {
        let low = render(Wave::Sine, 200.0, 0.5);
        let high = render(Wave::Sine, 8000.0, 0.5);
        let mut filter = Biquad::new(FilterKind::Lowpass, 1000.0, 0.0, RATE);
        let low_out: Vec<f32> = low.iter().map(|&s| filter.process(s)).collect();
        let mut filter = Biquad::new(FilterKind::Lowpass, 1000.0, 0.0, RATE);
        let high_out: Vec<f32> = high.iter().map(|&s| filter.process(s)).collect();
        assert!(rms(&low_out) / rms(&low) > 0.95);
        assert!(rms(&high_out) / rms(&high) < 0.03);
    }

    #[test]
    fn a_band_pass_keeps_its_band() {
        let mut gains = Vec::new();
        for frequency in [300.0, 2800.0, 12_000.0] {
            let input = render(Wave::Sine, frequency, 0.5);
            let mut filter = Biquad::new(FilterKind::Bandpass, 2800.0, 1.5, RATE);
            let output: Vec<f32> = input.iter().map(|&s| filter.process(s)).collect();
            gains.push(rms(&output[4800..]) / rms(&input[4800..]));
        }
        assert!((gains[1] - 1.0).abs() < 0.02, "{gains:?}");
        assert!(gains[0] < 0.2 && gains[2] < 0.3, "{gains:?}");
    }

    #[test]
    fn a_resonant_low_pass_rings_louder_at_its_frequency() {
        let input = render(Wave::Sine, 1000.0, 0.5);
        let mut filter = Biquad::new(FilterKind::Lowpass, 1000.0, 6.0, RATE);
        let output: Vec<f32> = input.iter().map(|&s| filter.process(s)).collect();
        let gain = rms(&output[4800..]) / rms(&input[4800..]);
        assert!((gain - 2.0).abs() < 0.05, "6 dB of resonance: {gain}");
    }

    #[test]
    fn noise_is_white_and_wraps() {
        let noise = Noise::new(1.0, RATE);
        assert_eq!(noise.len(), 48_000);
        assert!(!noise.is_empty());
        assert_eq!(noise.at(5), noise.at(48_005));
        assert_eq!(Noise::new(0.0, RATE).at(3), 0.0);
        let samples: Vec<f32> = (0..48_000).map(|index| noise.at(index)).collect();
        assert!((rms(&samples) - (1.0_f64 / 3.0).sqrt()).abs() < 0.01);
    }
}
