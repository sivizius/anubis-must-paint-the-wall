//! Gamepad rumble (#32): short pulses matching the phone's vibration when the
//! cat is picked up and put down, and a soothing purr while Anubis holds it.
//!
//! `GamepadHapticActuator.playEffect("dual-rumble", …)` sets the strength of two
//! motors and how long they run, not their frequency, so the purr is imitated
//! with gentle pulses of the weak motor at the rhythm of a cat's breathing.
//! A new effect replaces the one playing, so pulses are played one after another,
//! frame by frame, from a [`RumbleSchedule`].

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Navigator;

use super::vibration::Pattern;

/// One effect of both motors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    pub duration_ms: f64,
    /// Strength of the strong (low-frequency) motor, from 0 to 1.
    pub strong: f64,
    /// Strength of the weak (high-frequency) motor, from 0 to 1.
    pub weak: f64,
}

/// The pulses for picking up and putting down the cat: gentle, mostly the weak motor.
const CAT_PULSE_STRONG: f64 = 0.2;
const CAT_PULSE_WEAK: f64 = 0.5;

/// A cat breathes in and out in about two seconds; it purrs on both, a little softer out.
const BREATHING_IN: Pulse = Pulse {
    duration_ms: 900.0,
    strong: 0.0,
    weak: 0.12,
};
const BREATHING_OUT: Pulse = Pulse {
    duration_ms: 900.0,
    strong: 0.0,
    weak: 0.08,
};
/// The short pause after each half of a breath.
const BREATH_PAUSE_MS: f64 = 100.0;
/// The purr starts after the pick-up pulse has ended.
const PURR_DELAY_MS: f64 = 300.0;

/// Which half of a breath comes next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Breath {
    In,
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Purr {
    next_breath: Breath,
    /// When the next half of a breath starts, in milliseconds.
    next_at: f64,
}

/// Which pulses to play when; plain state, so it is tested without a browser.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RumbleSchedule {
    /// Pulses of a pattern, with the time to play them at (milliseconds), oldest first.
    pending: Vec<(f64, Pulse)>,
    purr: Option<Purr>,
}

impl RumbleSchedule {
    /// Plays a vibration pattern from `now` (milliseconds) as gentle pulses.
    pub fn play_pattern(&mut self, now: f64, pattern: Pattern) {
        let mut at = now;
        for (index, &milliseconds) in pattern.iter().enumerate() {
            let duration_ms = f64::from(milliseconds);
            if index % 2 == 0 {
                let pulse = Pulse {
                    duration_ms,
                    strong: CAT_PULSE_STRONG,
                    weak: CAT_PULSE_WEAK,
                };
                self.pending.push((at, pulse));
            }
            at += duration_ms;
        }
    }

    pub fn is_purring(&self) -> bool {
        self.purr.is_some()
    }

    /// Starts purring shortly after `now`, unless it already purrs.
    pub fn start_purring(&mut self, now: f64) {
        self.purr.get_or_insert(Purr {
            next_breath: Breath::In,
            next_at: now + PURR_DELAY_MS,
        });
    }

    pub fn stop_purring(&mut self) {
        self.purr = None;
    }

    /// Forgets every pulse not played yet, and stops purring.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.stop_purring();
    }

    /// The pulse to play at `now`, if one is due: the latest, as each replaces the one before.
    pub fn take_due(&mut self, now: f64) -> Option<Pulse> {
        let mut due = None;
        if let Some(purr) = &mut self.purr
            && now >= purr.next_at
        {
            let pulse = match purr.next_breath {
                Breath::In => BREATHING_IN,
                Breath::Out => BREATHING_OUT,
            };
            purr.next_breath = match purr.next_breath {
                Breath::In => Breath::Out,
                Breath::Out => Breath::In,
            };
            // From now rather than the planned time, so slow frames cause no bursts.
            purr.next_at = now + pulse.duration_ms + BREATH_PAUSE_MS;
            due = Some(pulse);
        }
        // Pulses of a pattern go over the purr.
        while let Some(&(at, pulse)) = self.pending.first()
            && at <= now
        {
            self.pending.remove(0);
            due = Some(pulse);
        }
        due
    }
}

/// Plays effects on all gamepads that can rumble.
pub struct Rumble {
    /// Ignores rejected effects (e.g. "preempted" by the next one), so they are no page errors.
    ignore: Closure<dyn FnMut(JsValue)>,
}

impl Rumble {
    pub fn new() -> Self {
        Self {
            ignore: Closure::new(|_: JsValue| {}),
        }
    }

    pub fn play(&self, navigator: &Navigator, pulse: Pulse) {
        let parameters = Object::new();
        for (name, value) in [
            ("duration", pulse.duration_ms),
            ("startDelay", 0.0),
            ("strongMagnitude", pulse.strong),
            ("weakMagnitude", pulse.weak),
        ] {
            let _ = Reflect::set(&parameters, &JsValue::from_str(name), &value.into());
        }
        for actuator in actuators(navigator) {
            let effect = JsValue::from_str("dual-rumble");
            self.call(
                &actuator,
                "playEffect",
                &[effect, parameters.clone().into()],
            );
        }
    }

    /// Stops the motors of all gamepads at once.
    pub fn stop(&self, navigator: &Navigator) {
        for actuator in actuators(navigator) {
            self.call(&actuator, "reset", &[]);
        }
    }

    /// Calls `method` of `actuator` if it has one, ignoring errors and rejections.
    fn call(&self, actuator: &JsValue, method: &str, arguments: &[JsValue]) {
        let Some(function) = Reflect::get(actuator, &JsValue::from_str(method))
            .ok()
            .and_then(|function| function.dyn_into::<Function>().ok())
        else {
            return;
        };
        let arguments: js_sys::Array = arguments.iter().collect();
        if let Ok(result) = function.apply(actuator, &arguments)
            && let Ok(promise) = result.dyn_into::<Promise>()
        {
            let _ = promise.catch(&self.ignore);
        }
    }
}

/// The haptic actuators of the connected gamepads, read like the input does: by their
/// properties, so tools can stand in for them. Older browsers have none; then nothing rumbles.
fn actuators(navigator: &Navigator) -> Vec<JsValue> {
    let Ok(gamepads) = navigator.get_gamepads() else {
        return Vec::new();
    };
    gamepads
        .iter()
        .filter(JsValue::is_object)
        .filter_map(|gamepad| Reflect::get(&gamepad, &JsValue::from_str("vibrationActuator")).ok())
        .filter(JsValue::is_object)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::vibration::{PICK_UP_PATTERN, PUT_DOWN_PATTERN};

    /// The pulses played every 10 ms from `from` to `to`, with their times.
    fn played(schedule: &mut RumbleSchedule, from: u32, to: u32) -> Vec<(u32, Pulse)> {
        (from..=to)
            .step_by(10)
            .filter_map(|now| Some((now, schedule.take_due(f64::from(now))?)))
            .collect()
    }

    #[test]
    fn patterns_play_their_on_times() {
        let mut schedule = RumbleSchedule::default();
        schedule.play_pattern(0.0, PUT_DOWN_PATTERN);
        let pulses = played(&mut schedule, 0, 1000);
        let times: Vec<_> = pulses.iter().map(|(at, _)| *at).collect();
        assert_eq!(times, [0, 120]);
        assert!(pulses.iter().all(|(_, pulse)| pulse.duration_ms == 25.0));
    }

    #[test]
    fn purrs_with_the_weak_motor_at_breathing_rhythm() {
        let mut schedule = RumbleSchedule::default();
        schedule.play_pattern(0.0, PICK_UP_PATTERN);
        schedule.start_purring(0.0);
        let pulses = played(&mut schedule, 0, 4000);
        let times: Vec<_> = pulses.iter().map(|(at, _)| *at).collect();
        assert_eq!(times, [0, 300, 1300, 2300, 3300]);
        assert!(pulses[1..].iter().all(|(_, pulse)| pulse.strong == 0.0));
        assert!(pulses[1..].iter().all(|(_, pulse)| pulse.weak <= 0.12));
    }

    #[test]
    fn stopping_ends_the_purr_and_clearing_forgets_patterns() {
        let mut schedule = RumbleSchedule::default();
        schedule.start_purring(0.0);
        assert!(schedule.is_purring());
        schedule.stop_purring();
        assert!(!schedule.is_purring());
        assert_eq!(schedule.take_due(1000.0), None);
        schedule.play_pattern(0.0, PICK_UP_PATTERN);
        schedule.clear();
        assert_eq!(schedule.take_due(1000.0), None);
    }
}
