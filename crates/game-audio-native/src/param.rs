//! A value that changes over time on its own, like Web Audio's `AudioParam`:
//! set at a time, ramped linearly or exponentially to a time, or moving
//! towards a target with a time constant. The envelopes, filter sweeps and
//! fades of the instruments are built from these, as in the browser.
//!
//! The events live in a fixed array, so that scheduling and reading them never
//! allocate (the audio callback does both).

/// The most events a value holds at once; more are ignored. An envelope needs four.
const CAPACITY: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// Jump to the value at the time.
    Set,
    /// Ramp linearly from the previous event, reaching the value at the time.
    Linear,
    /// Ramp exponentially from the previous event, reaching the value at the time.
    Exponential,
    /// From the time on, move towards the value with the time constant.
    Target(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Event {
    kind: Kind,
    time: f64,
    value: f32,
}

/// What the value is doing between events.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Segment {
    Hold,
    Target { target: f32, time_constant: f64 },
}

/// A value with its scheduled changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param {
    value: f32,
    events: [Event; CAPACITY],
    count: usize,
    /// The segment after the last event that has passed, and when that event was.
    segment: Segment,
    /// When the value was last computed, and the time and value at the start of a ramp.
    last_time: f64,
    ramp_from: (f64, f32),
}

impl Param {
    /// A value that stays `value` until something is scheduled.
    pub const fn new(value: f32) -> Self {
        Self {
            value,
            events: [Event {
                kind: Kind::Set,
                time: 0.0,
                value: 0.0,
            }; CAPACITY],
            count: 0,
            segment: Segment::Hold,
            last_time: f64::NEG_INFINITY,
            ramp_from: (f64::NEG_INFINITY, value),
        }
    }

    /// The value as last computed.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Jumps to `value` at `time` (`setValueAtTime`).
    pub fn set_at(&mut self, value: f32, time: f64) -> &mut Self {
        self.push(Kind::Set, time, value)
    }

    /// Reaches `value` at `time`, linearly from the previous event (`linearRampToValueAtTime`).
    pub fn linear_to(&mut self, value: f32, time: f64) -> &mut Self {
        self.push(Kind::Linear, time, value)
    }

    /// Reaches `value` at `time`, exponentially (`exponentialRampToValueAtTime`); both ends must be positive.
    pub fn exponential_to(&mut self, value: f32, time: f64) -> &mut Self {
        self.push(Kind::Exponential, time, value)
    }

    /// Moves towards `value` from `time` on, with `time_constant` (`setTargetAtTime`).
    pub fn target_at(&mut self, value: f32, time: f64, time_constant: f64) -> &mut Self {
        self.push(Kind::Target(time_constant.max(1e-6)), time, value)
    }

    /// Drops every event at or after `time` (`cancelScheduledValues`).
    pub fn cancel_from(&mut self, time: f64) -> &mut Self {
        while self.count > 0 && self.events[self.count - 1].time >= time {
            self.count -= 1;
        }
        self
    }

    /// Fades from the current value to `value` within `seconds` from `now`.
    pub fn ramp_to(&mut self, value: f32, now: f64, seconds: f64) {
        let current = self.at(now);
        self.cancel_from(now)
            .set_at(current, now)
            .linear_to(value, now + seconds);
    }

    /// Whether nothing is scheduled any more, and the value doesn't move.
    pub fn is_settled(&self) -> bool {
        self.count == 0 && self.segment == Segment::Hold
    }

    /// Inserts an event in time order (after events at the same time, as in Web Audio).
    fn push(&mut self, kind: Kind, time: f64, value: f32) -> &mut Self {
        if self.count == CAPACITY {
            return self;
        }
        let mut index = self.count;
        while index > 0 && self.events[index - 1].time > time {
            self.events[index] = self.events[index - 1];
            index -= 1;
        }
        self.events[index] = Event { kind, time, value };
        self.count += 1;
        if index == 0 && self.last_time > f64::NEG_INFINITY {
            // A ramp that becomes the next event starts from the value now.
            self.ramp_from = (self.last_time, self.value);
        }
        self
    }

    fn pop_front(&mut self) -> Event {
        let event = self.events[0];
        self.events.copy_within(1..self.count, 0);
        self.count -= 1;
        event
    }

    /// The value at `time`; times must not go backwards.
    pub fn at(&mut self, time: f64) -> f32 {
        let elapsed = time - self.last_time;
        if let Segment::Target {
            target,
            time_constant,
        } = self.segment
            && elapsed.is_finite()
        {
            let factor = (-elapsed / time_constant).exp() as f32;
            self.value = target + (self.value - target) * factor;
        }
        self.last_time = time;
        while self.count > 0 {
            let next = self.events[0];
            match next.kind {
                Kind::Linear | Kind::Exponential if next.time > time => {
                    self.value = self.ramp_value(next, time);
                    return self.value;
                }
                _ if next.time > time => return self.value,
                Kind::Target(time_constant) => {
                    self.pop_front();
                    // Moving since `next.time`, which may have been a moment ago.
                    let factor = (-(time - next.time) / time_constant).exp() as f32;
                    self.value = next.value + (self.value - next.value) * factor;
                    self.segment = Segment::Target {
                        target: next.value,
                        time_constant,
                    };
                }
                Kind::Set | Kind::Linear | Kind::Exponential => {
                    self.pop_front();
                    self.value = next.value;
                    self.segment = Segment::Hold;
                }
            }
            self.ramp_from = (next.time, self.value);
        }
        self.value
    }

    fn ramp_value(&self, ramp: Event, time: f64) -> f32 {
        let (start, from) = self.ramp_from;
        let length = ramp.time - start;
        if !length.is_finite() || length <= 0.0 {
            return from;
        }
        let progress = ((time - start) / length).clamp(0.0, 1.0);
        match ramp.kind {
            Kind::Exponential if from > 0.0 && ramp.value > 0.0 => {
                from * (ramp.value / from).powf(progress as f32)
            }
            _ => from + (ramp.value - from) * progress as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn holds_until_the_first_event() {
        let mut param = Param::new(0.25);
        param.set_at(1.0, 2.0);
        assert_eq!(param.at(0.0), 0.25);
        assert_eq!(param.at(1.99), 0.25);
        assert_eq!(param.at(2.0), 1.0);
        assert!(param.is_settled());
    }

    #[test]
    fn a_pluck_rises_and_decays_to_silence() {
        let mut param = Param::new(0.0);
        param
            .set_at(0.0, 1.0)
            .linear_to(0.8, 1.01)
            .target_at(0.0, 1.01, 0.1);
        assert_eq!(param.at(0.5), 0.0);
        assert!(close(param.at(1.0), 0.0));
        assert!(close(param.at(1.005), 0.4), "half way up");
        assert!(close(param.at(1.01), 0.8));
        assert!(
            close(param.at(1.11), 0.8 * (-1.0_f32).exp()),
            "one time constant"
        );
        let mut time = 1.11;
        while time < 3.0 {
            time += 1.0 / 48_000.0;
            param.at(time);
        }
        assert!(param.value() < 1e-6, "silent: {}", param.value());
    }

    #[test]
    fn a_held_note_ramps_up_holds_and_ramps_down() {
        let mut param = Param::new(0.0);
        param
            .set_at(0.0, 0.0)
            .linear_to(0.5, 0.1)
            .set_at(0.5, 1.0)
            .linear_to(0.0, 1.2);
        assert!(close(param.at(0.05), 0.25));
        assert!(close(param.at(0.6), 0.5));
        assert!(close(param.at(1.1), 0.25));
        assert_eq!(param.at(1.3), 0.0);
    }

    #[test]
    fn an_exponential_ramp_halves_in_equal_steps() {
        let mut param = Param::new(0.0);
        param.set_at(120.0, 0.0).exponential_to(30.0, 2.0);
        assert!(close(param.at(0.0), 120.0));
        assert!(close(param.at(1.0), 60.0));
        assert!(close(param.at(2.0), 30.0));
    }

    #[test]
    fn a_ramp_starts_from_where_the_value_is() {
        let mut param = Param::new(0.0);
        param.set_at(0.0, 0.0).linear_to(1.0, 1.0);
        assert!(close(param.at(0.5), 0.5));
        param.ramp_to(0.0, 0.5, 0.5);
        assert!(close(param.at(0.75), 0.25));
        assert_eq!(param.at(1.0), 0.0);
        assert_eq!(param.at(2.0), 0.0, "the old ramp is cancelled");
    }

    #[test]
    fn a_target_that_started_earlier_continues() {
        let mut param = Param::new(1.0);
        param.at(0.0);
        param.target_at(0.0, 0.0, 0.5);
        assert!(close(param.at(0.5), (-1.0_f32).exp()));
        param.cancel_from(0.6).target_at(1.0, 0.6, 0.1);
        assert!(close(param.at(0.6), (-1.2_f32).exp()));
        assert!(param.at(5.0) > 0.999);
    }

    #[test]
    fn too_many_events_are_ignored() {
        let mut param = Param::new(0.0);
        for step in 0..10 {
            param.set_at(step as f32, f64::from(step));
        }
        assert_eq!(param.at(100.0), (CAPACITY - 1) as f32);
    }
}
