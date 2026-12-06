//! Gamepads, mapped like the browser version's "standard" layout: left stick or
//! d-pad move and climb; A or the right trigger paint (or grab the ladder); the
//! shoulder buttons switch paints; Start pauses and resumes during a game; A or
//! Start restart after the end; Back (Select, View) switches the music and Y the
//! sound effects on or off.
//!
//! gilrs names the buttons by position: the shoulder buttons are its
//! `LeftTrigger`/`RightTrigger`, the triggers its `LeftTrigger2`/`RightTrigger2`.
//! [`StandardButton::from_gilrs`] translates them.

use gilrs::Button;

use super::Directions;

/// Buttons of the standard layout, numbered like the Gamepad API's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardButton {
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

impl StandardButton {
    /// Every button the game uses.
    pub const ALL: [Self; 11] = [
        Self::A,
        Self::Y,
        Self::LeftShoulder,
        Self::RightShoulder,
        Self::RightTrigger,
        Self::Back,
        Self::Start,
        Self::DpadUp,
        Self::DpadDown,
        Self::DpadLeft,
        Self::DpadRight,
    ];

    /// The button's bit in [`GamepadSnapshot::pressed`].
    pub const fn mask(self) -> u32 {
        1 << self as u32
    }

    /// gilrs' name of the button.
    pub const fn to_gilrs(self) -> Button {
        match self {
            Self::A => Button::South,
            Self::Y => Button::North,
            Self::LeftShoulder => Button::LeftTrigger,
            Self::RightShoulder => Button::RightTrigger,
            Self::RightTrigger => Button::RightTrigger2,
            Self::Back => Button::Select,
            Self::Start => Button::Start,
            Self::DpadUp => Button::DPadUp,
            Self::DpadDown => Button::DPadDown,
            Self::DpadLeft => Button::DPadLeft,
            Self::DpadRight => Button::DPadRight,
        }
    }

    /// The button of the standard layout that gilrs calls `button`, if the game uses it.
    pub fn from_gilrs(button: Button) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|standard| standard.to_gilrs() == button)
    }
}

/// How far a stick has to be pushed to count.
pub const GAMEPAD_DEAD_ZONE: f64 = 0.35;
/// How far an analogue button (a trigger) has to be pressed to count.
pub const BUTTON_PRESS_THRESHOLD: f64 = 0.5;

/// All connected gamepads at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadSnapshot {
    /// Buttons held on any gamepad, one bit per [`StandardButton`].
    pub pressed: u32,
    /// The left stick that is pushed furthest, per axis (`x`, `y`; down is positive, as in browsers).
    pub stick: (f64, f64),
}

impl GamepadSnapshot {
    /// Adds a button of one gamepad: pressed, or an analogue button pressed at least halfway.
    pub fn add_button(&mut self, button: StandardButton, pressed: bool, value: f64) {
        if pressed || value > BUTTON_PRESS_THRESHOLD {
            self.pressed |= button.mask();
        }
    }

    /// Adds the left stick of one gamepad, with gilrs' axes (up is positive): the one pushed
    /// furthest wins, per axis.
    pub fn add_stick(&mut self, x: f64, y_up: f64) {
        let y = -y_up;
        if x.abs() > self.stick.0.abs() {
            self.stick.0 = x;
        }
        if y.abs() > self.stick.1.abs() {
            self.stick.1 = y;
        }
    }

    fn is_held(&self, button: StandardButton) -> bool {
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
            left: x < -GAMEPAD_DEAD_ZONE || self.now.is_held(StandardButton::DpadLeft),
            right: x > GAMEPAD_DEAD_ZONE || self.now.is_held(StandardButton::DpadRight),
            up: y < -GAMEPAD_DEAD_ZONE || self.now.is_held(StandardButton::DpadUp),
            down: y > GAMEPAD_DEAD_ZONE || self.now.is_held(StandardButton::DpadDown),
        }
    }

    pub fn is_action_held(&self) -> bool {
        self.now.is_held(StandardButton::A) || self.now.is_held(StandardButton::RightTrigger)
    }

    /// Whether `button` went down since the last poll.
    fn was_pressed(&self, button: StandardButton) -> bool {
        self.now.is_held(button) && !self.previous.is_held(button)
    }

    /// What the buttons pressed since the last poll do.
    pub fn commands(&self, game_over: bool) -> impl Iterator<Item = GamepadCommand> {
        let restart = game_over
            && (self.was_pressed(StandardButton::A) || self.was_pressed(StandardButton::Start));
        let toggle_pause = !game_over && self.was_pressed(StandardButton::Start);
        [
            self.was_pressed(StandardButton::LeftShoulder)
                .then_some(GamepadCommand::CyclePaint(-1)),
            self.was_pressed(StandardButton::RightShoulder)
                .then_some(GamepadCommand::CyclePaint(1)),
            restart.then_some(GamepadCommand::Restart),
            self.was_pressed(StandardButton::Back)
                .then_some(GamepadCommand::ToggleMusic),
            self.was_pressed(StandardButton::Y)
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

    fn snapshot(pressed: &[StandardButton], stick: (f64, f64)) -> GamepadSnapshot {
        GamepadSnapshot {
            pressed: pressed.iter().fold(0, |mask, button| mask | button.mask()),
            stick,
        }
    }

    fn polled(pressed: &[StandardButton], stick: (f64, f64)) -> Gamepads {
        let mut gamepads = Gamepads::default();
        gamepads.update(&snapshot(pressed, stick));
        gamepads
    }

    #[test]
    fn gilrs_buttons_map_to_the_standard_layout() {
        assert_eq!(
            StandardButton::from_gilrs(Button::South),
            Some(StandardButton::A)
        );
        assert_eq!(
            StandardButton::from_gilrs(Button::LeftTrigger),
            Some(StandardButton::LeftShoulder)
        );
        assert_eq!(
            StandardButton::from_gilrs(Button::RightTrigger2),
            Some(StandardButton::RightTrigger)
        );
        assert_eq!(
            StandardButton::from_gilrs(Button::Select),
            Some(StandardButton::Back)
        );
        assert_eq!(StandardButton::from_gilrs(Button::East), None);
        for button in StandardButton::ALL {
            assert_eq!(StandardButton::from_gilrs(button.to_gilrs()), Some(button));
        }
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
    fn gilrs_sticks_point_up() {
        let mut snapshot = GamepadSnapshot::default();
        snapshot.add_stick(0.0, 0.9);
        let mut gamepads = Gamepads::default();
        gamepads.update(&snapshot);
        assert!(gamepads.directions().up && !gamepads.directions().down);
    }

    #[test]
    fn the_stick_pushed_furthest_wins() {
        let mut snapshot = GamepadSnapshot::default();
        snapshot.add_stick(0.5, 0.1);
        snapshot.add_stick(-0.2, -0.8);
        assert_eq!(snapshot.stick, (0.5, 0.8));
    }

    #[test]
    fn the_dpad_moves() {
        let directions = polled(
            &[StandardButton::DpadUp, StandardButton::DpadRight],
            (0.0, 0.0),
        )
        .directions();
        assert!(directions.up && directions.right && !directions.left && !directions.down);
    }

    #[test]
    fn a_and_the_right_trigger_paint() {
        assert!(polled(&[StandardButton::A], (0.0, 0.0)).is_action_held());
        assert!(polled(&[StandardButton::RightTrigger], (0.0, 0.0)).is_action_held());
        assert!(!polled(&[StandardButton::Start], (0.0, 0.0)).is_action_held());
    }

    #[test]
    fn analogue_triggers_count_when_pressed_halfway() {
        let mut snapshot = GamepadSnapshot::default();
        snapshot.add_button(StandardButton::RightTrigger, false, 0.4);
        assert_eq!(snapshot.pressed, 0);
        snapshot.add_button(StandardButton::RightTrigger, false, 0.6);
        assert_eq!(snapshot.pressed, StandardButton::RightTrigger.mask());
    }

    #[test]
    fn shoulder_buttons_switch_paints_once_per_press() {
        let mut gamepads = polled(&[StandardButton::RightShoulder], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::CyclePaint(1)]
        );
        gamepads.update(&snapshot(
            &[StandardButton::RightShoulder, StandardButton::LeftShoulder],
            (0.0, 0.0),
        ));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::CyclePaint(-1)]
        );
    }

    #[test]
    fn back_and_y_switch_the_sounds() {
        let gamepads = polled(&[StandardButton::Back, StandardButton::Y], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::ToggleMusic, GamepadCommand::ToggleEffects]
        );
    }

    #[test]
    fn start_pauses_during_a_game_and_restarts_after_it() {
        let mut gamepads = polled(&[StandardButton::Start], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(false).collect::<Vec<_>>(),
            [GamepadCommand::TogglePause]
        );
        assert_eq!(
            gamepads.commands(true).collect::<Vec<_>>(),
            [GamepadCommand::Restart]
        );
        gamepads.update(&snapshot(&[StandardButton::Start], (0.0, 0.0)));
        assert_eq!(gamepads.commands(false).count(), 0, "once per press");
        let gamepads = polled(&[StandardButton::A], (0.0, 0.0));
        assert_eq!(
            gamepads.commands(true).collect::<Vec<_>>(),
            [GamepadCommand::Restart]
        );
        assert_eq!(gamepads.commands(false).count(), 0, "A paints");
    }
}
