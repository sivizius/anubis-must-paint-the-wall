//! The running game in the browser: the core's [`Game`], the input, drawing
//! and storage, and what the browser events and the debug API do with them.

use std::cell::RefCell;

use game_core::{Event, Game, Input, PaintId, Rgb};
use game_render::{GameRenderer, MarginButton, Overlay, SoundSwitches, begin_frame};
use js_sys::{Date, Math};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, Window};

use crate::audio::Audio;
use crate::canvas::WebCanvas;
use crate::debug::DebugState;
use crate::device::Devices;
use crate::full_screen;
use crate::input::InputState;
use crate::input::gamepad::{GamepadCommand, GamepadSnapshot};
use crate::input::keyboard::KeyCommand;
use crate::main_loop::{FixedTimeStep, TIME_STEP};
use crate::page::Page;
use crate::share::Sharing;
use crate::storage::PaintStorage;

pub struct App {
    pub window: Window,
    pub page: Page,
    canvas: WebCanvas,
    renderer: GameRenderer,
    pub game: Game,
    pub input: InputState,
    time_step: FixedTimeStep,
    storage: PaintStorage,
    pub debug: DebugState,
    /// Vibration, gamepad rumble and the screen wake lock.
    pub devices: Devices,
    pub audio: Audio,
    /// Whether the credits are shown (the game waits meanwhile).
    credits_open: bool,
    /// Sharing the result from the end screen.
    pub sharing: Sharing,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` with the app, if it is running and not busy (an event fired while it is handling another).
pub fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|app| app.try_borrow_mut().ok()?.as_mut().map(f))
}

/// A random seed for the game, from `crypto.getRandomValues`, or from the clock if that fails.
fn random_seed(window: &Window) -> u64 {
    let mut bytes = [0_u8; 8];
    let from_crypto = window
        .crypto()
        .and_then(|crypto| crypto.get_random_values_with_u8_array(&mut bytes))
        .is_ok();
    if from_crypto {
        u64::from_le_bytes(bytes)
    } else {
        (Date::now() * Math::random()).to_bits()
    }
}

impl App {
    /// Starts the game on the page, with the paint selection from storage.
    pub fn start(window: &Window, page: Page, context: CanvasRenderingContext2d) {
        let document = window.document().expect("the page has a document");
        let storage = PaintStorage::open(window);
        let mut game = Game::new(random_seed(window));
        game.set_paint_selection(storage.load());
        page.show_custom_colour(game.paint_selection().custom_colour);
        let app = Self {
            window: window.clone(),
            page,
            canvas: WebCanvas::new(context, document),
            renderer: GameRenderer::new(),
            game,
            input: InputState::default(),
            time_step: FixedTimeStep::new(crate::main_loop::now(window)),
            storage,
            debug: DebugState::default(),
            devices: Devices::new(window),
            audio: Audio::new(window),
            credits_open: false,
            sharing: Sharing::new(window),
        };
        APP.with(|cell| *cell.borrow_mut() = Some(app));
        with_app(App::full_screen_changed);
    }

    // ---- Frames -------------------------------------------------------------

    /// One animation frame at timestamp `now` (milliseconds).
    pub fn frame(&mut self, now: f64) {
        let steps = self.time_step.advance(now);
        self.poll_gamepads();
        self.step(if self.credits_open { 0 } else { steps });
        self.devices.frame(now, &self.game);
        self.audio.update(&self.game);
        self.sharing.frame(now);
        self.page
            .show_paused(self.game.is_paused(), self.game.is_over());
        self.page.resize();
        self.draw();
    }

    /// Advances the game by `steps` fixed steps with the current input.
    pub fn step(&mut self, steps: u32) {
        for _ in 0..steps {
            let input = self.game_input();
            let events = self.game.update(TIME_STEP, &input).to_vec();
            self.audio.after_step(&self.game, &events);
            for event in events {
                self.handle_event(event);
            }
        }
    }

    /// The input of the next step: injected by the debug API, or from the devices.
    pub fn game_input(&self) -> Input {
        self.debug
            .input
            .unwrap_or_else(|| self.input.to_game_input())
    }

    /// Whether the action is held right now (a held pointer counts), like `isActionHeld` in game.js.
    pub fn is_action_held(&self) -> bool {
        let input = self.game_input();
        input.action || input.pointer.is_some()
    }

    fn handle_event(&mut self, event: Event) {
        if let Event::GameOver(_) = event {
            self.input.pointer.release();
        }
        self.devices.handle_event(event);
        self.debug.record(event, self.game.elapsed());
    }

    fn draw(&mut self) {
        let (width, height) = self.page.canvas_size();
        begin_frame(&mut self.canvas, &self.page.viewport, width, height);
        let overlay = Overlay {
            pointer: self.game_input().pointer.filter(|_| !self.game.is_over()),
            paint_layer_changed: self.game.take_paint_layer_dirty(),
            action_held: self.is_action_held(),
            sound: SoundSwitches {
                vibration: self.devices.haptics_enabled(),
                ..self.audio.switches()
            },
            credits_open: self.credits_open,
            share: self.sharing.button(),
        };
        self.renderer.draw(&mut self.canvas, &self.game, &overlay);
    }

    // ---- Game commands --------------------------------------------------------

    /// Starts a new day.
    pub fn restart(&mut self) {
        self.game.reset();
        self.input.pointer.release();
        self.release_touch_button();
    }

    pub fn select_paint(&mut self, id: PaintId) {
        self.game.select_paint(id);
        self.save_paint_selection();
    }

    pub fn cycle_paint(&mut self, step: i32) {
        self.game.cycle_paint(step);
        self.save_paint_selection();
    }

    pub fn set_custom_colour(&mut self, colour: Rgb) {
        self.game.set_custom_colour(colour);
        self.save_paint_selection();
        self.page.show_custom_colour(colour);
    }

    fn save_paint_selection(&self) {
        self.storage.save(self.game.paint_selection());
    }

    // ---- Pausing and secrets ------------------------------------------------------

    /// Pauses the game: nothing stays held, and the devices stop purring and rumbling.
    pub fn pause(&mut self) {
        self.game.pause();
        self.release_all_input();
        if self.game.is_paused() {
            self.devices.stop_haptics();
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.game.is_paused() {
            self.game.resume();
        } else {
            self.pause();
        }
    }

    /// A click or tap anywhere resumes a paused game; returns whether it did.
    pub fn resume_by_tap(&mut self) -> bool {
        let paused = self.game.is_paused();
        self.game.resume();
        paused
    }

    /// Paints are switched during a game, not while it is paused.
    fn cycle_paint_unless_paused(&mut self, step: i32) {
        if !self.game.is_paused() {
            self.cycle_paint(step);
        }
    }

    /// A deep press at view position `position`: returns the secret it revealed, if any.
    pub fn deep_press(&mut self, position: (f64, f64)) -> Option<Event> {
        let (x, y) = position;
        let event = self.game.deep_press(x, y)?;
        self.handle_event(event);
        // A deep press happens between steps, so its sound is played here.
        self.audio.after_step(&self.game, &[event]);
        Some(event)
    }

    // ---- Input ------------------------------------------------------------------

    pub fn key_command(&mut self, command: KeyCommand) {
        match command {
            KeyCommand::Restart => self.restart(),
            KeyCommand::CyclePaint(step) => self.cycle_paint_unless_paused(step),
            KeyCommand::TogglePause => self.close_credits_or_toggle_pause(),
            KeyCommand::ToggleMusic => self.audio.toggle_music(),
            KeyCommand::ToggleEffects => self.audio.toggle_effects(),
            KeyCommand::ToggleCredits => self.credits_open = !self.credits_open,
            KeyCommand::ToggleFullScreen => full_screen::toggle(&self.window),
            KeyCommand::Share => self.share_result(),
        }
    }

    /// The pause button of the touch controls: like the pause key.
    pub fn press_pause_button(&mut self) {
        self.close_credits_or_toggle_pause();
    }

    // ---- Full screen and sharing -----------------------------------------------------

    /// The page entered or left full screen (or the game started): updates the
    /// button, and turns a phone to landscape.
    pub fn full_screen_changed(&mut self) {
        let active = self
            .window
            .document()
            .is_some_and(|document| full_screen::is_active(&document));
        self.page
            .show_full_screen(full_screen::is_offered(&self.window), active);
        full_screen::full_screen_changed(&self.window);
    }

    /// Shares the result of the game that ended (a key press, click or tap).
    pub fn share_result(&mut self) {
        self.sharing.share(&self.window, &self.game, &self.renderer);
    }

    /// A click or tap on the canvas, at view position `position`: the end screen's share button
    /// reacts to clicks rather than presses, as browsers only share on those.
    pub fn click_canvas(&mut self, position: (f64, f64)) {
        let (x, y) = position;
        if self.game.is_share_button_at(x, y) {
            self.share_result();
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

    /// A click or tap on a button in the left margin.
    pub fn press_margin_button(&mut self, button: MarginButton) {
        match button {
            MarginButton::Music => self.audio.toggle_music(),
            MarginButton::Effects => self.audio.toggle_effects(),
            MarginButton::Vibration => self.devices.toggle_haptics(),
            MarginButton::Credits => self.credits_open = !self.credits_open,
        }
    }

    fn poll_gamepads(&mut self) {
        let snapshot = read_gamepads(&self.window);
        self.input.gamepads.update(&snapshot);
        let commands: Vec<_> = self.input.gamepads.commands(self.game.is_over()).collect();
        for command in commands {
            match command {
                GamepadCommand::Restart => self.restart(),
                GamepadCommand::CyclePaint(step) => self.cycle_paint_unless_paused(step),
                GamepadCommand::TogglePause => self.toggle_pause(),
                GamepadCommand::ToggleMusic => self.audio.toggle_music(),
                GamepadCommand::ToggleEffects => self.audio.toggle_effects(),
            }
        }
    }

    /// A pointer went down on the canvas at view position `position`; returns whether it is held
    /// (and has to be captured), or was a click on a button.
    pub fn press_canvas(&mut self, id: i32, position: (f64, f64)) -> bool {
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
        if self.resume_by_tap() {
            return false;
        }
        if self.game.is_over() {
            if self.game.is_retry_button_at(x, y) {
                self.restart();
            }
            return false;
        }
        if let Some(paint) = self.game.paint_swatch_at(x, y) {
            // The custom colour's swatch is covered by the colour picker, which selects it itself.
            self.select_paint(paint);
            return false;
        }
        self.input.pointer.hold(id, position);
        true
    }

    pub fn move_on_canvas(&mut self, id: i32, position: (f64, f64)) {
        if !self.game.is_over() {
            self.input.pointer.move_to(id, position);
        }
    }

    /// The action button went down; returns whether it is held (and has to be captured).
    pub fn press_touch_button(&mut self) -> bool {
        if self.resume_by_tap() {
            return false;
        }
        if self.game.is_over() {
            self.restart();
            return false;
        }
        self.input.touch.press_button();
        self.page.show_touch_button(true);
        true
    }

    pub fn release_touch_button(&mut self) {
        self.input.touch.release_button();
        self.page.show_touch_button(false);
    }

    /// A finger touched (or slid on) the d-pad at a position in CSS pixels.
    pub fn touch_dpad(&mut self, id: i32, client_x: f64, client_y: f64) {
        let directions = self.page.dpad_directions_at(client_x, client_y);
        self.input.touch.touch_dpad(id, directions);
        self.page.show_dpad(directions);
    }

    pub fn release_dpad(&mut self) {
        self.input.touch.release_dpad();
        self.page.show_dpad(self.input.touch.directions());
    }

    /// The page lost focus or was hidden: nothing may stay "held".
    pub fn release_all_input(&mut self) {
        self.input.release_all();
        self.page.show_touch_button(false);
        self.page.show_dpad(self.input.touch.directions());
    }
}

/// All connected gamepads, or none if the browser does not allow them (e.g. a permissions policy).
/// Gamepads and buttons are read by their properties, without checking their class, so that
/// tools can stand in for them.
fn read_gamepads(window: &Window) -> GamepadSnapshot {
    let mut snapshot = GamepadSnapshot::default();
    let Ok(gamepads) = window.navigator().get_gamepads() else {
        return snapshot;
    };
    for gamepad in gamepads.iter() {
        if !gamepad.is_object() {
            continue; // an empty slot
        }
        let gamepad: web_sys::Gamepad = gamepad.unchecked_into();
        for (index, button) in gamepad.buttons().iter().enumerate() {
            if button.is_object() {
                let button: web_sys::GamepadButton = button.unchecked_into();
                snapshot.add_button(index, button.pressed(), button.value());
            }
        }
        let axes = gamepad.axes();
        let axis = |index| axes.get(index).as_f64().unwrap_or(0.0);
        snapshot.add_stick(axis(0), axis(1));
    }
    snapshot
}
