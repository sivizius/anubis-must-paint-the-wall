//! The keyboard, mapped like the browser version's: arrow keys or WASD move and
//! climb, Space paints (and restarts after the end), C and Shift+C switch to the
//! next or previous paint, M and N switch the music and the sound effects on or
//! off, V the vibration (gamepad rumble), I shows the credits, P or Esc pause and
//! resume (Esc closes the credits first, if they are open), F or F11 enter and
//! leave full screen, and S shares the result on the end screen.
//!
//! Keys are read by their position ([`KeyCode`], like `KeyboardEvent.code`), so
//! WASD stays where it is on any keyboard layout.

use winit::keyboard::KeyCode;

use super::Directions;

/// What a held key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Left,
    Right,
    Up,
    Down,
    Action,
}

/// Keys that are held down.
const KEY_BINDINGS: [(KeyCode, Control); 9] = [
    (KeyCode::ArrowLeft, Control::Left),
    (KeyCode::KeyA, Control::Left),
    (KeyCode::ArrowRight, Control::Right),
    (KeyCode::KeyD, Control::Right),
    (KeyCode::ArrowUp, Control::Up),
    (KeyCode::KeyW, Control::Up),
    (KeyCode::ArrowDown, Control::Down),
    (KeyCode::KeyS, Control::Down),
    (KeyCode::Space, Control::Action),
];

/// The key that restarts the game after the end.
const RESTART_KEY: KeyCode = KeyCode::Space;
/// The key that switches paints (backwards with Shift).
const CYCLE_PAINT_KEY: KeyCode = KeyCode::KeyC;
/// The key that shares the result on the end screen (it moves down during a game).
const SHARE_KEY: KeyCode = KeyCode::KeyS;
/// Keys that do something once per press, whatever else is going on.
const COMMAND_KEYS: [(KeyCode, KeyCommand); 6] = [
    (KeyCode::KeyM, KeyCommand::ToggleMusic),
    (KeyCode::KeyN, KeyCommand::ToggleEffects),
    (KeyCode::KeyV, KeyCommand::ToggleHaptics),
    (KeyCode::KeyI, KeyCommand::ToggleCredits),
    (KeyCode::KeyF, KeyCommand::ToggleFullScreen),
    (KeyCode::F11, KeyCommand::ToggleFullScreen),
];

/// The keys that pause and resume the game (Esc also closes the credits).
const PAUSE_KEYS: [KeyCode; 2] = [KeyCode::KeyP, KeyCode::Escape];

/// Something a key press does once, rather than while held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCommand {
    Restart,
    /// Select the next (1) or previous (-1) paint.
    CyclePaint(i32),
    ToggleMusic,
    ToggleEffects,
    /// Switch the gamepad rumble on or off.
    ToggleHaptics,
    /// Show or hide the credits.
    ToggleCredits,
    /// Close the credits if they are open, else pause or resume the game.
    TogglePause,
    ToggleFullScreen,
    /// Share the result of the game that ended.
    Share,
}

/// The modifier keys held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    /// Ctrl, Alt or the logo key: shortcuts of the system, which the game leaves alone.
    pub shortcut: bool,
}

/// What pressing the key `code` does once; `repeat` is set for presses repeated by holding the key.
pub fn key_command(
    code: KeyCode,
    repeat: bool,
    modifiers: Modifiers,
    game_over: bool,
) -> Option<KeyCommand> {
    if modifiers.shortcut {
        None
    } else if code == RESTART_KEY && game_over {
        Some(KeyCommand::Restart)
    } else if repeat {
        None
    } else if code == SHARE_KEY && game_over {
        Some(KeyCommand::Share)
    } else if PAUSE_KEYS.contains(&code) {
        Some(KeyCommand::TogglePause)
    } else if code == CYCLE_PAINT_KEY {
        Some(KeyCommand::CyclePaint(if modifiers.shift { -1 } else { 1 }))
    } else {
        COMMAND_KEYS
            .iter()
            .find(|(key, _)| *key == code)
            .map(|(_, command)| *command)
    }
}

/// The keys held down.
#[derive(Clone, Debug, Default)]
pub struct Keyboard {
    held: [bool; KEY_BINDINGS.len()],
}

impl Keyboard {
    pub fn press(&mut self, code: KeyCode) {
        self.set_held(code, true);
    }

    pub fn release(&mut self, code: KeyCode) {
        self.set_held(code, false);
    }

    pub fn release_all(&mut self) {
        self.held = Default::default();
    }

    fn set_held(&mut self, code: KeyCode, held: bool) {
        if let Some(index) = KEY_BINDINGS.iter().position(|(key, _)| *key == code) {
            self.held[index] = held;
        }
    }

    /// Whether any key bound to `control` is held.
    fn is_held(&self, control: Control) -> bool {
        KEY_BINDINGS
            .iter()
            .zip(self.held)
            .any(|((_, bound), held)| held && *bound == control)
    }

    pub fn directions(&self) -> Directions {
        Directions {
            left: self.is_held(Control::Left),
            right: self.is_held(Control::Right),
            up: self.is_held(Control::Up),
            down: self.is_held(Control::Down),
        }
    }

    pub fn is_action_held(&self) -> bool {
        self.is_held(Control::Action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Modifiers = Modifiers {
        shift: false,
        shortcut: false,
    };
    const SHIFT: Modifiers = Modifiers {
        shift: true,
        shortcut: false,
    };

    #[test]
    fn arrows_and_wasd_move() {
        let mut keyboard = Keyboard::default();
        keyboard.press(KeyCode::KeyW);
        keyboard.press(KeyCode::ArrowRight);
        let directions = keyboard.directions();
        assert!(directions.up && directions.right && !directions.left && !directions.down);
        assert!(!keyboard.is_action_held());
        keyboard.press(KeyCode::Space);
        assert!(keyboard.is_action_held());
    }

    #[test]
    fn a_direction_stays_held_while_either_key_is() {
        let mut keyboard = Keyboard::default();
        keyboard.press(KeyCode::KeyA);
        keyboard.press(KeyCode::ArrowLeft);
        keyboard.release(KeyCode::KeyA);
        assert!(keyboard.directions().left);
        keyboard.release(KeyCode::ArrowLeft);
        assert!(!keyboard.directions().left);
    }

    #[test]
    fn other_keys_are_ignored() {
        let mut keyboard = Keyboard::default();
        keyboard.press(KeyCode::KeyQ);
        assert_eq!(keyboard.directions(), Directions::default());
        assert!(!keyboard.is_action_held());
    }

    #[test]
    fn releasing_all_keys() {
        let mut keyboard = Keyboard::default();
        keyboard.press(KeyCode::KeyS);
        keyboard.press(KeyCode::Space);
        keyboard.release_all();
        assert_eq!(keyboard.directions(), Directions::default());
        assert!(!keyboard.is_action_held());
    }

    #[test]
    fn c_switches_paints_and_space_restarts() {
        assert_eq!(
            key_command(KeyCode::KeyC, false, PLAIN, false),
            Some(KeyCommand::CyclePaint(1))
        );
        assert_eq!(
            key_command(KeyCode::KeyC, false, SHIFT, true),
            Some(KeyCommand::CyclePaint(-1))
        );
        assert_eq!(key_command(KeyCode::KeyC, true, PLAIN, false), None);
        assert_eq!(
            key_command(KeyCode::Space, false, PLAIN, true),
            Some(KeyCommand::Restart)
        );
        assert_eq!(
            key_command(KeyCode::Space, true, PLAIN, true),
            Some(KeyCommand::Restart),
            "even held down, like the browser version"
        );
        assert_eq!(key_command(KeyCode::Space, false, PLAIN, false), None);
    }

    #[test]
    fn switches_and_credits() {
        for (key, command) in [
            (KeyCode::KeyM, KeyCommand::ToggleMusic),
            (KeyCode::KeyN, KeyCommand::ToggleEffects),
            (KeyCode::KeyV, KeyCommand::ToggleHaptics),
            (KeyCode::KeyI, KeyCommand::ToggleCredits),
            (KeyCode::KeyF, KeyCommand::ToggleFullScreen),
            (KeyCode::F11, KeyCommand::ToggleFullScreen),
        ] {
            assert_eq!(key_command(key, false, PLAIN, false), Some(command));
            assert_eq!(key_command(key, false, PLAIN, true), Some(command));
            assert_eq!(key_command(key, true, PLAIN, false), None, "held down");
        }
    }

    #[test]
    fn p_and_escape_pause() {
        for key in [KeyCode::KeyP, KeyCode::Escape] {
            assert_eq!(
                key_command(key, false, PLAIN, false),
                Some(KeyCommand::TogglePause)
            );
            assert_eq!(key_command(key, true, PLAIN, false), None);
        }
    }

    #[test]
    fn s_shares_only_on_the_end_screen() {
        assert_eq!(
            key_command(KeyCode::KeyS, false, PLAIN, true),
            Some(KeyCommand::Share)
        );
        assert_eq!(key_command(KeyCode::KeyS, false, PLAIN, false), None);
    }

    #[test]
    fn shortcuts_of_the_system_are_left_alone() {
        let ctrl = Modifiers {
            shift: false,
            shortcut: true,
        };
        assert_eq!(key_command(KeyCode::KeyC, false, ctrl, false), None);
        assert_eq!(key_command(KeyCode::Space, false, ctrl, true), None);
    }
}
