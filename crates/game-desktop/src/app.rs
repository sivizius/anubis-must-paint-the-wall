//! The running game on the desktop: the core's [`Game`], the input, drawing,
//! settings, rumble and sound, and what the window's events do with them.
//!
//! Everything here is independent of the window system, so it is tested
//! without a display: what only the platform can do (full screen, the
//! clipboard, the gamepads' motors) is handed out as [`Request`]s, which
//! `window.rs` carries out after each event and frame.

use game_core::{Event, Game, Input, PaintId};
use game_render::{
    Canvas, GameRenderer, MarginButton, Overlay, SoundSwitches, Viewport, begin_frame,
};

use crate::audio::GameAudio;
use crate::haptics::{Haptics, Rumble};
use crate::input::InputState;
use crate::input::gamepad::{GamepadCommand, GamepadSnapshot};
use crate::input::keyboard::{KeyCommand, Modifiers, key_command};
use crate::main_loop::{FixedTimeStep, TIME_STEP};
use crate::settings::{Settings, SettingsStore};
use crate::share::{Sharing, text_with_link};

use winit::keyboard::KeyCode;

/// Something only the platform can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    ToggleFullScreen,
    /// Copy this text to the clipboard, then call [`App::copied`].
    Copy(String),
    /// Play a pulse on the gamepads' motors, or stop them.
    Rumble(Rumble),
}

pub struct App {
    pub game: Game,
    renderer: GameRenderer,
    pub input: InputState,
    time_step: FixedTimeStep,
    settings: Settings,
    store: SettingsStore,
    audio: Box<dyn GameAudio>,
    haptics: Haptics,
    /// Whether the credits are shown (the game waits meanwhile).
    credits_open: bool,
    sharing: Sharing,
    /// Whether the window has the focus and is shown.
    active: bool,
    /// The timestamp of the last frame (milliseconds).
    now: f64,
    requests: Vec<Request>,
}

impl App {
    /// Starts a game seeded with `seed` at `now` (milliseconds), with the settings from `store`;
    /// `can_copy` is whether there is a clipboard to share the result with.
    pub fn new(
        seed: u64,
        store: SettingsStore,
        mut audio: Box<dyn GameAudio>,
        can_copy: bool,
        now: f64,
    ) -> Self {
        let settings = store.load();
        let mut game = Game::new(seed);
        game.set_paint_selection(settings.paint);
        audio.set_music(settings.music);
        audio.set_effects(settings.effects);
        Self {
            game,
            renderer: GameRenderer::new(),
            input: InputState::default(),
            time_step: FixedTimeStep::new(now),
            haptics: Haptics::new(settings.haptics),
            settings,
            store,
            audio,
            credits_open: false,
            sharing: Sharing::new(can_copy),
            active: true,
            now,
            requests: Vec::new(),
        }
    }

    /// What the platform has to do, since it last asked.
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    // ---- Frames -------------------------------------------------------------

    /// One frame at timestamp `now` (milliseconds), with the gamepads as they are now.
    pub fn frame(&mut self, now: f64, gamepads: &GamepadSnapshot) {
        self.now = now;
        let steps = self.time_step.advance(now);
        self.poll_gamepads(gamepads);
        self.step(if self.credits_open { 0 } else { steps });
        if let Some(rumble) = self.haptics.frame(now, &self.game, self.active) {
            self.requests.push(Request::Rumble(rumble));
        }
        self.audio.update(&self.game);
    }

    /// Advances the game by `steps` fixed steps with the current input.
    pub fn step(&mut self, steps: u32) {
        for _ in 0..steps {
            let input = self.game_input();
            let events = self.game.update(TIME_STEP, &input).to_vec();
            self.audio.on_events(&events, &self.game);
            for event in events {
                self.handle_event(event);
            }
        }
    }

    pub fn game_input(&self) -> Input {
        self.input.to_game_input()
    }

    /// Whether the action is held right now (a held pointer counts).
    pub fn is_action_held(&self) -> bool {
        let input = self.game_input();
        input.action || input.pointer.is_some()
    }

    fn handle_event(&mut self, event: Event) {
        if let Event::GameOver(_) = event {
            self.input.pointer.release();
        }
        self.haptics.handle_event(event);
    }

    /// Draws the frame on `canvas`, filling it with the view letterboxed.
    pub fn draw(&mut self, canvas: &mut dyn Canvas, width: u32, height: u32) {
        let (width, height) = (f64::from(width), f64::from(height));
        begin_frame(canvas, &Viewport::fit(width, height), width, height);
        let overlay = Overlay {
            pointer: self.game_input().pointer.filter(|_| !self.game.is_over()),
            paint_layer_changed: self.game.take_paint_layer_dirty(),
            action_held: self.is_action_held(),
            sound: self.switches(),
            credits_open: self.credits_open,
            share: self.sharing.button(self.now),
        };
        self.renderer.draw(canvas, &self.game, &overlay);
    }

    // ---- Settings -------------------------------------------------------------

    /// The switches, as the buttons in the margin show them.
    pub fn switches(&self) -> SoundSwitches {
        SoundSwitches {
            music: self.settings.music,
            effects: self.settings.effects,
            vibration: self.haptics.is_enabled(),
        }
    }

    pub fn credits_open(&self) -> bool {
        self.credits_open
    }

    pub fn toggle_music(&mut self) {
        self.settings.music = !self.settings.music;
        self.audio.set_music(self.settings.music);
        self.save_switches();
    }

    pub fn toggle_effects(&mut self) {
        self.settings.effects = !self.settings.effects;
        self.audio.set_effects(self.settings.effects);
        self.save_switches();
    }

    pub fn toggle_haptics(&mut self) {
        self.settings.haptics = !self.settings.haptics;
        self.haptics.set_enabled(self.settings.haptics);
        self.take_rumble();
        self.save_switches();
    }

    fn save_switches(&self) {
        // The disk may be full or read-only; the switches just aren't remembered.
        let _ = self.store.save_switches(&self.settings);
    }

    fn save_paint_selection(&mut self) {
        self.settings.paint = *self.game.paint_selection();
        let _ = self.store.save_paint(&self.settings.paint);
    }

    // ---- Game commands --------------------------------------------------------

    /// Starts a new day.
    pub fn restart(&mut self) {
        self.game.reset();
        self.input.pointer.release();
    }

    pub fn select_paint(&mut self, id: PaintId) {
        self.game.select_paint(id);
        self.save_paint_selection();
    }

    pub fn cycle_paint(&mut self, step: i32) {
        if !self.game.is_paused() {
            self.game.cycle_paint(step);
            self.save_paint_selection();
        }
    }

    /// Pauses the game: nothing stays held, and the gamepads stop rumbling.
    pub fn pause(&mut self) {
        self.game.pause();
        self.input.release_all();
        if self.game.is_paused() {
            self.haptics.stop();
            self.take_rumble();
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.game.is_paused() {
            self.game.resume();
        } else {
            self.pause();
        }
    }

    /// Esc and P: close the credits if they are open, else pause or resume a running game.
    fn close_credits_or_toggle_pause(&mut self) {
        if self.credits_open {
            self.credits_open = false;
        } else if !self.game.is_over() {
            self.toggle_pause();
        }
    }

    /// Copies the result of the game that ended to the clipboard.
    pub fn share_result(&mut self) {
        if self.sharing.available
            && let Some(result) = self.game.day_result()
        {
            self.requests.push(Request::Copy(text_with_link(&result)));
        }
    }

    /// The platform copied the result; the button says so for a moment.
    pub fn copied(&mut self) {
        self.sharing.copied(self.now);
    }

    /// A stop of the motors goes out at once, not with the next frame.
    fn take_rumble(&mut self) {
        if let Some(rumble) = self.haptics.frame(self.now, &self.game, self.active) {
            self.requests.push(Request::Rumble(rumble));
        }
    }

    // ---- Window ---------------------------------------------------------------

    /// Whether the window has the focus and is shown.
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// The window gained or lost the focus, or was shown again or minimised: away from it, the
    /// game pauses (and stays paused when the player is back), and nothing stays held.
    pub fn set_active(&mut self, active: bool) {
        if self.active == active {
            return;
        }
        self.active = active;
        self.audio.set_window_active(active);
        if !active {
            self.input.release_all();
            self.pause();
            self.haptics.stop();
            self.take_rumble();
        }
    }

    // ---- Keyboard ---------------------------------------------------------------

    pub fn key_down(&mut self, code: KeyCode, repeat: bool, modifiers: Modifiers) {
        if !modifiers.shortcut {
            self.input.keyboard.press(code);
        }
        if let Some(command) = key_command(code, repeat, modifiers, self.game.is_over()) {
            self.key_command(command);
        }
    }

    pub fn key_up(&mut self, code: KeyCode) {
        self.input.keyboard.release(code);
    }

    pub fn key_command(&mut self, command: KeyCommand) {
        match command {
            KeyCommand::Restart => self.restart(),
            KeyCommand::CyclePaint(step) => self.cycle_paint(step),
            KeyCommand::TogglePause => self.close_credits_or_toggle_pause(),
            KeyCommand::ToggleMusic => self.toggle_music(),
            KeyCommand::ToggleEffects => self.toggle_effects(),
            KeyCommand::ToggleHaptics => self.toggle_haptics(),
            KeyCommand::ToggleCredits => self.credits_open = !self.credits_open,
            KeyCommand::ToggleFullScreen => self.requests.push(Request::ToggleFullScreen),
            KeyCommand::Share => self.share_result(),
        }
    }

    // ---- Gamepads ---------------------------------------------------------------

    fn poll_gamepads(&mut self, snapshot: &GamepadSnapshot) {
        self.input.gamepads.update(snapshot);
        let commands: Vec<_> = self.input.gamepads.commands(self.game.is_over()).collect();
        for command in commands {
            match command {
                GamepadCommand::Restart => self.restart(),
                GamepadCommand::CyclePaint(step) => self.cycle_paint(step),
                GamepadCommand::TogglePause => self.toggle_pause(),
                GamepadCommand::ToggleMusic => self.toggle_music(),
                GamepadCommand::ToggleEffects => self.toggle_effects(),
            }
        }
    }

    // ---- Mouse and touch --------------------------------------------------------------

    /// A click on a button in the left margin.
    pub fn press_margin_button(&mut self, button: MarginButton) {
        match button {
            MarginButton::Music => self.toggle_music(),
            MarginButton::Effects => self.toggle_effects(),
            MarginButton::Vibration => self.toggle_haptics(),
            MarginButton::Credits => self.credits_open = !self.credits_open,
        }
    }

    /// The mouse button or a finger went down at view position `position`; returns whether it
    /// is held (Anubis walks towards it), rather than a click on a button.
    pub fn press(&mut self, id: u64, position: (f64, f64)) -> bool {
        let (x, y) = position;
        if self.credits_open {
            self.credits_open = false;
            return false;
        }
        // The buttons in the margin work while paused, without resuming.
        if let Some(button) = MarginButton::at(x, y) {
            self.press_margin_button(button);
            return false;
        }
        if self.game.is_paused() {
            self.game.resume();
            return false;
        }
        if self.game.is_over() {
            if self.game.is_retry_button_at(x, y) {
                self.restart();
            }
            return false;
        }
        if let Some(paint) = self.game.paint_swatch_at(x, y) {
            self.select_paint(paint);
            return false;
        }
        self.input.pointer.hold(id, position);
        true
    }

    /// The pointer `id` moved to view position `position`.
    pub fn move_to(&mut self, id: u64, position: (f64, f64)) {
        if !self.game.is_over() {
            self.input.pointer.move_to(id, position);
        }
    }

    /// The pointer `id` went up at view position `position`: a click, for the share button.
    pub fn release(&mut self, id: u64, position: (f64, f64)) {
        self.input.pointer.lift(id);
        let (x, y) = position;
        if self.game.is_over() && self.game.is_share_button_at(x, y) {
            self.share_result();
        }
    }

    /// The pointer `id` was taken away (a cancelled touch): no click.
    pub fn cancel(&mut self, id: u64) {
        self.input.pointer.lift(id);
    }
}

#[cfg(test)]
mod tests {
    use game_core::layout::{RETRY_BUTTON, SHARE_BUTTON};
    use game_core::{Outcome, PAINTS, PlayerState};
    use game_render_skia::SkiaCanvas;

    use super::*;
    use crate::audio::Silent;
    use crate::input::gamepad::StandardButton;
    use crate::input::pointer::MOUSE;

    const PLAIN: Modifiers = Modifiers {
        shift: false,
        shortcut: false,
    };

    fn app() -> App {
        App::new(42, SettingsStore::nowhere(), Box::new(Silent), true, 0.0)
    }

    /// Plays `frames` frames at 60 Hz from `from` (milliseconds); returns the time after them.
    fn play(app: &mut App, from: f64, frames: u32, gamepads: &GamepadSnapshot) -> f64 {
        let mut now = from;
        for _ in 0..frames {
            now += 1000.0 / 60.0;
            app.frame(now, gamepads);
        }
        now
    }

    fn end_the_game(app: &mut App) {
        app.game.set_elapsed(1.0e6);
        app.step(1);
        assert!(app.game.is_over(), "night fell");
    }

    /// Records the sound hook's calls.
    #[derive(Default)]
    struct Recorder {
        log: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    }

    impl GameAudio for Recorder {
        fn on_events(&mut self, events: &[Event], _game: &Game) {
            for event in events {
                self.log.borrow_mut().push(format!("{event:?}"));
            }
        }
        fn update(&mut self, _game: &Game) {
            self.log.borrow_mut().push("update".into());
        }
        fn set_music(&mut self, on: bool) {
            self.log.borrow_mut().push(format!("music {on}"));
        }
        fn set_effects(&mut self, on: bool) {
            self.log.borrow_mut().push(format!("effects {on}"));
        }
        fn set_window_active(&mut self, active: bool) {
            self.log.borrow_mut().push(format!("active {active}"));
        }
    }

    #[test]
    fn the_keyboard_walks_anubis() {
        let mut app = app();
        let x = app.game.player().x;
        app.key_down(KeyCode::ArrowRight, false, PLAIN);
        play(&mut app, 0.0, 30, &GamepadSnapshot::default());
        assert!(app.game.player().x > x);
        app.key_up(KeyCode::ArrowRight);
        assert_eq!(app.game_input(), Input::default());
    }

    #[test]
    fn the_pointer_walks_anubis_while_held() {
        let mut app = app();
        let x = app.game.player().x;
        let target = (x - 200.0, game_core::layout::FLOOR_Y - 30.0);
        assert!(app.press(MOUSE, target));
        assert!(app.is_action_held());
        play(&mut app, 0.0, 30, &GamepadSnapshot::default());
        assert!(app.game.player().x < x);
        app.move_to(MOUSE, (x + 300.0, target.1));
        assert_eq!(app.game_input().pointer, Some((x + 300.0, target.1)));
        app.release(MOUSE, target);
        assert_eq!(app.game_input().pointer, None);
    }

    #[test]
    fn a_gamepad_walks_anubis_and_switches_paints() {
        let mut app = app();
        let x = app.game.player().x;
        let paint = app.game.paint_selection().id;
        let mut gamepads = GamepadSnapshot::default();
        gamepads.add_stick(0.9, 0.0);
        gamepads.add_button(StandardButton::RightShoulder, true, 1.0);
        play(&mut app, 0.0, 30, &gamepads);
        assert!(app.game.player().x > x);
        assert_eq!(
            app.game.paint_selection().id.index(),
            (paint.index() + 1) % PAINTS.len(),
            "once per press"
        );
    }

    #[test]
    fn start_pauses_and_resumes() {
        let mut app = app();
        let start = GamepadSnapshot {
            pressed: StandardButton::Start.mask(),
            stick: (0.0, 0.0),
        };
        let now = play(&mut app, 0.0, 1, &start);
        assert!(app.game.is_paused());
        let now = play(&mut app, now, 1, &GamepadSnapshot::default());
        play(&mut app, now, 1, &start);
        assert!(!app.game.is_paused());
    }

    #[test]
    fn p_pauses_and_a_click_resumes() {
        let mut app = app();
        app.key_down(KeyCode::ArrowLeft, false, PLAIN);
        app.key_down(KeyCode::KeyP, false, PLAIN);
        assert!(app.game.is_paused());
        assert_eq!(app.game_input(), Input::default(), "nothing stays held");
        assert!(!app.press(MOUSE, (400.0, 300.0)), "the click only resumes");
        assert!(!app.game.is_paused());
    }

    #[test]
    fn leaving_the_window_pauses() {
        let log = std::rc::Rc::default();
        let recorder = Recorder {
            log: std::rc::Rc::clone(&log),
        };
        let mut app = App::new(1, SettingsStore::nowhere(), Box::new(recorder), true, 0.0);
        app.key_down(KeyCode::Space, false, PLAIN);
        app.set_active(false);
        assert!(app.game.is_paused() && !app.is_active());
        assert_eq!(app.game_input(), Input::default());
        app.set_active(true);
        assert!(
            app.game.is_paused(),
            "stays paused until the player resumes"
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["music true", "effects true", "active false", "active true"]
        );
    }

    #[test]
    fn escape_closes_the_credits_first() {
        let mut app = app();
        app.key_down(KeyCode::KeyI, false, PLAIN);
        assert!(app.credits_open());
        play(&mut app, 0.0, 10, &GamepadSnapshot::default());
        assert_eq!(app.game.elapsed(), 0.0, "the game waits");
        app.key_down(KeyCode::Escape, false, PLAIN);
        assert!(!app.credits_open() && !app.game.is_paused());
        app.press_margin_button(MarginButton::Credits);
        assert!(!app.press(MOUSE, (400.0, 300.0)), "a click closes them");
        assert!(!app.credits_open());
    }

    #[test]
    fn switches_reach_the_sound_and_the_margin() {
        let log = std::rc::Rc::default();
        let recorder = Recorder {
            log: std::rc::Rc::clone(&log),
        };
        let mut app = App::new(1, SettingsStore::nowhere(), Box::new(recorder), true, 0.0);
        app.key_down(KeyCode::KeyM, false, PLAIN);
        app.press_margin_button(MarginButton::Effects);
        app.key_down(KeyCode::KeyV, false, PLAIN);
        assert_eq!(
            app.switches(),
            SoundSwitches {
                music: false,
                effects: false,
                vibration: false
            }
        );
        assert_eq!(
            app.take_requests(),
            [Request::Rumble(Rumble::Stop)],
            "the motors stop at once"
        );
        let margin = MarginButton::Music.rect();
        assert!(!app.press(MOUSE, (margin.x + 1.0, margin.y + 1.0)));
        assert!(app.switches().music);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "music true",
                "effects true",
                "music false",
                "effects false",
                "music true"
            ]
        );
    }

    #[test]
    fn switches_and_paints_are_saved() {
        let directory = std::env::temp_dir()
            .join(format!("game-desktop-test-{}", std::process::id()))
            .join("app");
        let _ = std::fs::remove_dir_all(&directory);
        let store = SettingsStore::in_directory(&directory);
        let mut app = App::new(1, store.clone(), Box::new(Silent), true, 0.0);
        app.key_down(KeyCode::KeyN, false, PLAIN);
        app.key_down(
            KeyCode::KeyC,
            false,
            Modifiers {
                shift: true,
                ..PLAIN
            },
        );
        let saved = store.load();
        assert!(!saved.effects && saved.music && saved.haptics);
        assert_eq!(saved.paint, *app.game.paint_selection());
        let again = App::new(2, store, Box::new(Silent), true, 0.0);
        assert_eq!(again.game.paint_selection(), app.game.paint_selection());
        assert!(!again.switches().effects);
    }

    #[test]
    fn swatches_select_paints() {
        let mut app = app();
        let paint = PAINTS[2].id;
        let swatch = (0..800)
            .flat_map(|x| (0..450).map(move |y| (f64::from(x), f64::from(y))))
            .find(|&(x, y)| app.game.paint_swatch_at(x, y) == Some(paint))
            .expect("a swatch");
        assert!(!app.press(MOUSE, swatch));
        assert_eq!(app.game.paint_selection().id, paint);
    }

    #[test]
    fn the_end_screen_retries_and_copies_the_result() {
        let mut app = app();
        end_the_game(&mut app);
        assert_eq!(app.game.outcome(), Some(Outcome::Night));
        let share = (SHARE_BUTTON.x + 2.0, SHARE_BUTTON.y + 2.0);
        assert!(!app.press(MOUSE, share));
        app.release(MOUSE, share);
        let requests = app.take_requests();
        assert!(
            matches!(requests.as_slice(), [Request::Copy(text)] if text.contains("Night fell"))
        );
        app.copied();
        app.key_down(KeyCode::KeyS, false, PLAIN);
        assert_eq!(app.take_requests().len(), 1, "S copies too");
        let retry = (RETRY_BUTTON.x + 2.0, RETRY_BUTTON.y + 2.0);
        assert!(!app.press(MOUSE, retry));
        assert!(!app.game.is_over());
    }

    #[test]
    fn without_a_clipboard_nothing_is_copied() {
        let mut app = App::new(1, SettingsStore::nowhere(), Box::new(Silent), false, 0.0);
        end_the_game(&mut app);
        app.share_result();
        assert!(app.take_requests().is_empty());
    }

    #[test]
    fn space_and_a_restart_after_the_end() {
        let mut app = app();
        end_the_game(&mut app);
        app.key_down(KeyCode::Space, false, PLAIN);
        assert!(!app.game.is_over());
        end_the_game(&mut app);
        let a = GamepadSnapshot {
            pressed: StandardButton::A.mask(),
            stick: (0.0, 0.0),
        };
        play(&mut app, 0.0, 1, &a);
        assert!(!app.game.is_over());
    }

    #[test]
    fn f_asks_for_full_screen() {
        let mut app = app();
        app.key_down(KeyCode::F11, false, PLAIN);
        assert_eq!(app.take_requests(), [Request::ToggleFullScreen]);
        assert!(app.take_requests().is_empty());
    }

    #[test]
    fn carrying_the_cat_purrs_until_paused() {
        let mut app = app();
        app.game.player_mut().state = PlayerState::CarryingCat;
        play(&mut app, 0.0, 30, &GamepadSnapshot::default());
        let requests = app.take_requests();
        assert!(matches!(
            requests.as_slice(),
            [Request::Rumble(Rumble::Play(_))]
        ));
        app.pause();
        assert_eq!(app.take_requests(), [Request::Rumble(Rumble::Stop)]);
    }

    #[test]
    fn draws_a_letterboxed_frame() {
        let mut app = app();
        play(&mut app, 0.0, 5, &GamepadSnapshot::default());
        let mut canvas = SkiaCanvas::new(1000, 450).expect("a canvas");
        app.draw(&mut canvas, 1000, 450);
        let pixmap = canvas.pixmap();
        let background = pixmap.pixel(5, 225).expect("in the letterbox");
        let wall = pixmap.pixel(500, 150).expect("in the view");
        assert_eq!(background.alpha(), 255);
        assert_ne!(
            (background.red(), background.green(), background.blue()),
            (wall.red(), wall.green(), wall.blue())
        );
    }
}
