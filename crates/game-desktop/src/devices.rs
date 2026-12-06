//! The gamepads, through gilrs: their buttons and sticks once per frame, and
//! their motors for the rumble. Without gamepad support (an unknown platform,
//! no access to the devices), the game simply sees none.

use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks};
use gilrs::{Axis, Gilrs};

use crate::haptics::{Pulse, Rumble};
use crate::input::gamepad::{GamepadSnapshot, StandardButton};

pub struct Gamepads {
    gilrs: Option<Gilrs>,
    /// The pulse playing; a new one replaces it.
    effect: Option<Effect>,
}

impl Default for Gamepads {
    fn default() -> Self {
        Self::new()
    }
}

impl Gamepads {
    pub fn new() -> Self {
        Self {
            gilrs: Gilrs::new().ok(),
            effect: None,
        }
    }

    /// All connected gamepads as they are now.
    pub fn poll(&mut self) -> GamepadSnapshot {
        let mut snapshot = GamepadSnapshot::default();
        let Some(gilrs) = &mut self.gilrs else {
            return snapshot;
        };
        // The events update gilrs' state of each gamepad, which is read below.
        while gilrs.next_event().is_some() {}
        for (_, gamepad) in gilrs.gamepads() {
            for button in StandardButton::ALL {
                let button_data = gamepad.button_data(button.to_gilrs());
                let value = button_data.map_or(0.0, |data| f64::from(data.value()));
                let pressed = button_data.is_some_and(|data| data.is_pressed());
                snapshot.add_button(button, pressed, value);
            }
            snapshot.add_stick(
                f64::from(gamepad.value(Axis::LeftStickX)),
                f64::from(gamepad.value(Axis::LeftStickY)),
            );
        }
        snapshot
    }

    /// Plays a pulse on every gamepad that can rumble, or stops them.
    pub fn rumble(&mut self, rumble: Rumble) {
        if let Some(effect) = self.effect.take() {
            let _ = effect.stop();
        }
        if let Rumble::Play(pulse) = rumble {
            self.effect = self.play(pulse);
        }
    }

    fn play(&mut self, pulse: Pulse) -> Option<Effect> {
        let gilrs = self.gilrs.as_mut()?;
        let duration = Ticks::from_ms(pulse.duration_ms.round() as u32);
        let scheduling = Replay {
            play_for: duration,
            ..Replay::default()
        };
        let magnitude = |strength: f64| (strength.clamp(0.0, 1.0) * f64::from(u16::MAX)) as u16;
        let mut builder = EffectBuilder::new();
        builder
            .add_effect(BaseEffect {
                kind: BaseEffectType::Strong {
                    magnitude: magnitude(pulse.strong),
                },
                scheduling,
                ..BaseEffect::default()
            })
            .add_effect(BaseEffect {
                kind: BaseEffectType::Weak {
                    magnitude: magnitude(pulse.weak),
                },
                scheduling,
                ..BaseEffect::default()
            })
            .repeat(Repeat::For(duration));
        let mut any = false;
        for (_, gamepad) in gilrs.gamepads() {
            if gamepad.is_ff_supported() {
                builder.add_gamepad(&gamepad);
                any = true;
            }
        }
        if !any {
            return None;
        }
        let effect = builder.finish(gilrs).ok()?;
        effect.play().ok()?;
        Some(effect)
    }
}
