//! The main loop's clock: the game advances in fixed steps of 1/60 s, like the
//! browser version (see `docs/adr/0001-rust-wasm.md`, section 5), whatever the
//! refresh rate of the screen.

/// Length of one step of the game, in seconds.
pub const TIME_STEP: f64 = 1.0 / 60.0;
/// The most steps per frame, so a stalled window does not cause a huge jump.
const MAX_STEPS_PER_FRAME: u32 = 3;
/// Frames that are this much shorter than a step still count as a whole one (rounding of timestamps).
const STEP_TOLERANCE: f64 = 1e-6;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Accumulates real time and hands it out in steps of [`TIME_STEP`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedTimeStep {
    /// Timestamp of the last frame, in milliseconds.
    last_frame: f64,
    /// Time not yet stepped, in seconds.
    accumulated: f64,
}

impl FixedTimeStep {
    /// Starts counting at `now` (milliseconds).
    pub fn new(now: f64) -> Self {
        Self {
            last_frame: now,
            accumulated: 0.0,
        }
    }

    /// How many steps to take in the frame at `now` (milliseconds).
    pub fn advance(&mut self, now: f64) -> u32 {
        let elapsed = ((now - self.last_frame) / MILLISECONDS_PER_SECOND).max(0.0);
        self.last_frame = now;
        let most = f64::from(MAX_STEPS_PER_FRAME) * TIME_STEP;
        self.accumulated = (self.accumulated + elapsed).min(most);
        let steps = ((self.accumulated + STEP_TOLERANCE) / TIME_STEP).floor();
        self.accumulated = (self.accumulated - steps * TIME_STEP).max(0.0);
        steps as u32
    }
}

/// How long a frame lasts on a screen refreshing at `millihertz` (as winit reports it), in
/// milliseconds; 60 Hz if the screen does not say.
pub fn frame_interval(millihertz: Option<u32>) -> f64 {
    const FALLBACK_HERTZ: f64 = 60.0;
    let hertz = millihertz
        .map(|millihertz| f64::from(millihertz) / 1000.0)
        .filter(|hertz| *hertz >= 1.0)
        .unwrap_or(FALLBACK_HERTZ);
    MILLISECONDS_PER_SECOND / hertz
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_60_HZ: f64 = 1000.0 / 60.0;

    #[test]
    fn one_step_per_frame_at_60_hz() {
        let mut time_step = FixedTimeStep::new(0.0);
        let mut now = 0.0;
        for _ in 0..1000 {
            now += FRAME_60_HZ;
            assert_eq!(time_step.advance(now), 1);
        }
    }

    #[test]
    fn faster_screens_step_every_other_frame() {
        let mut time_step = FixedTimeStep::new(0.0);
        let frame_120_hz = 1000.0 / 120.0;
        let steps: Vec<u32> = (1..=6)
            .map(|frame| time_step.advance(f64::from(frame) * frame_120_hz))
            .collect();
        assert_eq!(steps, [0, 1, 0, 1, 0, 1]);
    }

    #[test]
    fn slow_frames_take_a_few_steps_at_most() {
        let mut time_step = FixedTimeStep::new(0.0);
        assert_eq!(time_step.advance(2.0 * FRAME_60_HZ), 2);
        assert_eq!(time_step.advance(10_000.0), MAX_STEPS_PER_FRAME);
        assert_eq!(time_step.advance(10_000.0 + FRAME_60_HZ), 1, "no backlog");
    }

    #[test]
    fn time_going_backwards_takes_no_step() {
        let mut time_step = FixedTimeStep::new(100.0);
        assert_eq!(time_step.advance(50.0), 0);
    }

    #[test]
    fn frames_last_as_long_as_the_screen_refreshes() {
        assert_eq!(frame_interval(Some(120_000)), 1000.0 / 120.0);
        assert_eq!(frame_interval(None), FRAME_60_HZ);
        assert_eq!(frame_interval(Some(0)), FRAME_60_HZ, "unknown");
    }
}
