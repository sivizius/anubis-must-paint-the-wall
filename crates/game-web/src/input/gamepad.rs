//! Gamepads, in the "standard" button layout of the Gamepad API: left stick or
//! d-pad move and climb; A or the right trigger paint (or grab the ladder); the
//! shoulder buttons switch paints; Start pauses and resumes during a game; A or
//! Start restart after the end; Back (Select, View) switches the music and Y the
//! sound effects on or off.

use super::Directions;

/// Buttons of the standard layout, by index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamepadButton {
    A = 0,
    Y = 3,
    LeftShoulder = 4,
    RightShoulder = 5,
    RightTrigger = 7,
    Back = 8,
    Start = 9,
    DpadUp = 12,
    DpadDown = 13,
    DpadLeft = 14,
    DpadRight = 15,
}

impl GamepadButton {
    /// The button's bit in [`GamepadSnapshot::pressed`].
    pub const fn mask(self) -> u32 {
        1 << self as u32
    }
}

/// How far a stick has to be pushed to count.
pub const GAMEPAD_DEAD_ZONE: f64 = 0.35;
/// How far an analogue button (a trigger) has to be pressed to count.
pub const BUTTON_PRESS_THRESHOLD: f64 = 0.5;

/// All connected gamepads at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadSnapshot {
    /// Buttons held on any gamepad, one bit per button index (only the first 32 buttons).
    pub pressed: u32,
    /// The left stick that is pushed furthest, per axis (`x`, `y`; down is positive).
    pub stick: (f64, f64),
}

impl GamepadSnapshot {
    /// Adds a button of one gamepad.
    pub fn add_button(&mut self, index: usize, pressed: bool, value: f64) {
        if index < 32 && (pressed || value > BUTTON_PRESS_THRESHOLD) {
            self.pressed |= 1 << index;
        }
    }

    /// Adds the left stick of one gamepad: the one pushed furthest wins, per axis.
    pub fn add_stick(&mut self, x: f64, y: f64) {
        if x.abs() > self.stick.0.abs() {
            self.stick.0 = x;
        }
        if y.abs() > self.stick.1.abs() {
            self.stick.1 = y;
        }
    }

    fn is_held(&self, button: GamepadButton) -> bool {
        self.pressed & button.mask() != 0
    }
}

/// Something a gamepad button does once per press, rather than while held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamepadCommand {
    Restart,
    /// Select the next (1) or previous (-1) paint.
    CyclePaint(i32),
    ToggleMusic,
    ToggleEffects,
    TogglePause,
}

/// The gamepads' state, polled once per frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gamepads {
    now: GamepadSnapshot,
    previous: GamepadSnapshot,
}

impl Gamepads {
    pub fn update(&mut self, snapshot: &GamepadSnapshot) {
        self.previous = self.now;
        self.now = *snapshot;
    }

    pub fn directions(&self) -> Directions {
        let (x, y) = self.now.stick;
        Directions {
            left: x < -GAMEPAD_DEAD_ZONE || self.now.is_held(GamepadButton::DpadLeft),
            right: x > GAMEPAD_DEAD_ZONE || self.now.is_held(GamepadButton::DpadRight),
            up: y < -GAMEPAD_DEAD_ZONE || self.now.is_held(GamepadButton::DpadUp),
            down: y > GAMEPAD_DEAD_ZONE || self.now.is_held(GamepadButton::DpadDown),
        }
    }

    pub fn is_action_held(&self) -> bool {
        self.now.is_held(GamepadButton::A) || self.now.is_held(GamepadButton::RightTrigger)
    }

    /// Whether `button` went down since the last poll.
    fn was_pressed(&self, button: GamepadButton) -> bool {
        self.now.is_held(button) && !self.previous.is_held(button)
    }

    /// What the buttons pressed since the last poll do.
    pub fn commands(&self, game_over: bool) -> impl Iterator<Item = GamepadCommand> {
        let restart = game_over
            && (self.was_pressed(GamepadButton::A) || self.was_pressed(GamepadButton::Start));
        let toggle_pause = !game_over && self.was_pressed(GamepadButton::Start);
        [
            self.was_pressed(GamepadButton::LeftShoulder)
                .then_some(GamepadCommand::CyclePaint(-1)),
            self.was_pressed(GamepadButton::RightShoulder)
                .then_some(GamepadCommand::CyclePaint(1)),
            restart.then_some(GamepadCommand::Restart),
            self.was_pressed(GamepadButton::Back)
                .then_some(GamepadCommand::ToggleMusic),
            self.was_pressed(GamepadButton::Y)
                .then_some(GamepadCommand::ToggleEffects),
            toggle_pause.then_some(GamepadCommand::TogglePause),
        ]
        .into_iter()
        .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polled(pressed: &[GamepadButton], stick: (f64, f64)) -> Gamepads {
        let mut gamepads = Gamepads::default();
        gamepads.update(&GamepadSnapshot {
            pressed: pressed.iter().fold(0, |mask, button| mask | button.mask()),
            stick,
        });
        gamepads
    }

    #[test]
    fn the_stick_moves_outside_the_dead_zone() {
        assert_eq!(
            polled(&[], (0.3, -0.34)).directions(),
            Directions::default()
        );
        let directions = polled(&[], (-0.5, 0.36)).directions();
        assert!(directions.left && directions.down && !directions.right && !directions.up);
    }

    #[test]
    fn the_dpad_moves() {
        let directions = polled(
            &[GamepadButton::DpadUp, GamepadButton::DpadRight],
            (0.0, 0.0),
        )
        .directions();
        assert!(directions.up && directions.right && !directions.left && !directions.down);
    }

    #[test]
    fn a_and_the_right_trigger_paint() {
        assert!(polled(&[GamepadButton::A], (0.0, 0.0)).is_action_held());
        assert!(polled(&[GamepadButton::RightTrigger], (0.0, 0.0)).is_action_held());
        assert!(!polled(&[GamepadButton::Start], (0.0, 0.0)).is_action_held());
    }

    #[test]
    fn analogue_triggers_count_when_pressed_halfway() {
        let mut snapshot = GamepadSnapshot::default();
        snapshot.add_button(GamepadButton::RightTrigger as usize, false, 0.4);
        assert_eq!(snapshot.pressed, 0);
        snapshot.add_button(GamepadButton::RightTrigger as usize, false, 0.6);
        assert_eq!(snapshot.pressed, GamepadButton::RightTrigger.mask());
        snapshot.add_button(40, true, 1.0);
        assert_eq!(snapshot.pressed, GamepadButton::RightTrigger.mask());
    }

    #[test]
    fn the_stick_pushed_furthest_wins() {
        let mut snapshot = GamepadSnapshot::default();
        snapshot.add_stick(0.5, -0.1);
        snapshot.add_stick(-0.2, 0.8);
        assert_eq!(snapshot.stick, (0.5, 0.8));
    }

    #[test]
    fn shoulder_buttons_switch_paints_once_per_press() {
        let mut gamepads = polled(&[GamepadButton::RightShoulder], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::CyclePaint(1)]
        );
        gamepads.update(&GamepadSnapshot {
            pressed: GamepadButton::RightShoulder.mask() | GamepadButton::LeftShoulder.mask(),
            stick: (0.0, 0.0),
        });
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::CyclePaint(-1)]
        );
    }

    #[test]
    fn back_and_y_switch_the_sounds_once_per_press() {
        let mut gamepads = polled(&[GamepadButton::Back, GamepadButton::Y], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::ToggleMusic, GamepadCommand::ToggleEffects]
        );
        gamepads.update(&GamepadSnapshot {
            pressed: GamepadButton::Back.mask(),
            stick: (0.0, 0.0),
        });
        assert_eq!(gamepads.commands(true).count(), 0, "still held");
    }

    #[test]
    fn a_or_start_restart_after_the_end() {
        let gamepads = polled(&[GamepadButton::Start], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(true).collect::<Vec<_>>(),
            [GamepadCommand::Restart]
        );
        let gamepads = polled(&[GamepadButton::A], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(true).collect::<Vec<_>>(),
            [GamepadCommand::Restart]
        );
    }

    #[test]
    fn start_pauses_during_a_game() {
        let mut gamepads = polled(&[GamepadButton::Start], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::TogglePause]
        );
        gamepads.update(&GamepadSnapshot {
            pressed: GamepadButton::Start.mask(),
            stick: (0.0, 0.0),
        });
        assert_eq!(gamepads.commands(false).count(), 0, "once per press");
        let gamepads = polled(&[GamepadButton::A], (0.0, 0.0));
        assert_eq!(gamepads.commands(false).count(), 0, "A paints");
    }
}
