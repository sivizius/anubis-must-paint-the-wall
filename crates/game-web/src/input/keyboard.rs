//! The keyboard: arrow keys or WASD move and climb, Space paints (and restarts
//! after the end), C and Shift+C switch to the next or previous paint, M and N
//! switch the music and the sound effects on or off, I shows the credits, P or
//! Esc pause and resume (Esc closes the credits first, if they are open), F enters
//! and leaves full screen, and S shares the result on the end screen.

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

/// Keys that are held down, by `KeyboardEvent.code` (independent of the keyboard layout).
const KEY_BINDINGS: [(&str, Control); 9] = [
    ("ArrowLeft", Control::Left),
    ("KeyA", Control::Left),
    ("ArrowRight", Control::Right),
    ("KeyD", Control::Right),
    ("ArrowUp", Control::Up),
    ("KeyW", Control::Up),
    ("ArrowDown", Control::Down),
    ("KeyS", Control::Down),
    ("Space", Control::Action),
];

/// Keys that would scroll the page.
const SCROLL_KEYS: [&str; 5] = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"];

/// The key that restarts the game after the end.
const RESTART_KEY: &str = "Space";
/// The key that switches paints (backwards with Shift).
const CYCLE_PAINT_KEY: &str = "KeyC";
/// The key that shares the result on the end screen (it moves down during a game).
const SHARE_KEY: &str = "KeyS";
/// Keys that do something once per press, whatever else is going on.
const COMMAND_KEYS: [(&str, KeyCommand); 4] = [
    ("KeyM", KeyCommand::ToggleMusic),
    ("KeyN", KeyCommand::ToggleEffects),
    ("KeyI", KeyCommand::ToggleCredits),
    ("KeyF", KeyCommand::ToggleFullScreen),
];

/// The keys that pause and resume the game (Esc also closes the credits).
const PAUSE_KEYS: [&str; 2] = ["KeyP", "Escape"];

/// Whether the browser's default action of a key (scrolling) has to be prevented.
pub fn prevents_scrolling(code: &str) -> bool {
    SCROLL_KEYS.contains(&code)
}

/// Something a key press does once, rather than while held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCommand {
    Restart,
    /// Select the next (1) or previous (-1) paint.
    CyclePaint(i32),
    ToggleMusic,
    ToggleEffects,
    /// Show or hide the credits.
    ToggleCredits,
    /// Close the credits if they are open, else pause or resume the game.
    TogglePause,
    ToggleFullScreen,
    /// Share the result of the game that ended.
    Share,
}

/// What pressing the key `code` does once; `repeat` is set for presses repeated by holding the key.
pub fn key_command(code: &str, repeat: bool, shift: bool, game_over: bool) -> Option<KeyCommand> {
    if code == RESTART_KEY && game_over {
        Some(KeyCommand::Restart)
    } else if repeat {
        None
    } else if code == SHARE_KEY && game_over {
        Some(KeyCommand::Share)
    } else if PAUSE_KEYS.contains(&code) {
        Some(KeyCommand::TogglePause)
    } else if code == CYCLE_PAINT_KEY {
        Some(KeyCommand::CyclePaint(if shift { -1 } else { 1 }))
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
    pub fn press(&mut self, code: &str) {
        self.set_held(code, true);
    }

    pub fn release(&mut self, code: &str) {
        self.set_held(code, false);
    }

    pub fn release_all(&mut self) {
        self.held = Default::default();
    }

    fn set_held(&mut self, code: &str, held: bool) {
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

    #[test]
    fn arrows_and_wasd_move() {
        let mut keyboard = Keyboard::default();
        keyboard.press("KeyW");
        keyboard.press("ArrowRight");
        let directions = keyboard.directions();
        assert!(directions.up && directions.right && !directions.left && !directions.down);
        assert!(!keyboard.is_action_held());
        keyboard.press("Space");
        assert!(keyboard.is_action_held());
    }

    #[test]
    fn a_direction_stays_held_while_either_key_is() {
        let mut keyboard = Keyboard::default();
        keyboard.press("KeyA");
        keyboard.press("ArrowLeft");
        keyboard.release("KeyA");
        assert!(keyboard.directions().left);
        keyboard.release("ArrowLeft");
        assert!(!keyboard.directions().left);
    }

    #[test]
    fn other_keys_are_ignored() {
        let mut keyboard = Keyboard::default();
        keyboard.press("KeyQ");
        assert_eq!(keyboard.directions(), Directions::default());
        assert!(!keyboard.is_action_held());
    }

    #[test]
    fn releasing_all_keys() {
        let mut keyboard = Keyboard::default();
        keyboard.press("KeyS");
        keyboard.press("Space");
        keyboard.release_all();
        assert_eq!(keyboard.directions(), Directions::default());
        assert!(!keyboard.is_action_held());
    }

    #[test]
    fn commands() {
        assert_eq!(
            key_command("KeyC", false, false, false),
            Some(KeyCommand::CyclePaint(1))
        );
        assert_eq!(
            key_command("KeyC", false, true, true),
            Some(KeyCommand::CyclePaint(-1))
        );
        assert_eq!(key_command("KeyC", true, false, false), None, "held down");
        assert_eq!(
            key_command("Space", false, false, true),
            Some(KeyCommand::Restart)
        );
        assert_eq!(key_command("Space", false, false, false), None);
    }

    #[test]
    fn sound_and_credits_keys() {
        assert_eq!(
            key_command("KeyM", false, false, false),
            Some(KeyCommand::ToggleMusic)
        );
        assert_eq!(
            key_command("KeyN", false, false, true),
            Some(KeyCommand::ToggleEffects)
        );
        assert_eq!(
            key_command("KeyI", false, false, false),
            Some(KeyCommand::ToggleCredits)
        );
        assert_eq!(key_command("KeyM", true, false, false), None, "held down");
    }

    #[test]
    fn p_and_escape_pause_or_close_the_credits() {
        for key in ["KeyP", "Escape"] {
            assert_eq!(
                key_command(key, false, false, false),
                Some(KeyCommand::TogglePause)
            );
            assert_eq!(key_command(key, true, false, false), None, "held down");
        }
    }

    #[test]
    fn f_toggles_full_screen() {
        for game_over in [false, true] {
            assert_eq!(
                key_command("KeyF", false, false, game_over),
                Some(KeyCommand::ToggleFullScreen)
            );
        }
        assert_eq!(key_command("KeyF", true, false, false), None, "held down");
    }

    #[test]
    fn s_shares_only_on_the_end_screen() {
        assert_eq!(
            key_command("KeyS", false, false, true),
            Some(KeyCommand::Share)
        );
        assert_eq!(key_command("KeyS", true, false, true), None, "held down");
        assert_eq!(key_command("KeyS", false, false, false), None, "moves down");
    }

    #[test]
    fn arrows_and_space_do_not_scroll() {
        assert!(prevents_scrolling("ArrowDown") && prevents_scrolling("Space"));
        assert!(!prevents_scrolling("KeyW"));
    }
}
