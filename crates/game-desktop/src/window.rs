//! The window, with winit: its events go to the [`App`], and its frames are
//! drawn by tiny-skia on the CPU and shown with softbuffer, at the window's
//! full resolution in physical pixels (sharp on high-DPI screens), with the
//! view letterboxed like in the browser.
//!
//! Frames are paced to the screen's refresh rate: winit wakes the loop up when
//! the next one is due, and the app advances the game in fixed steps.

use std::error::Error;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use game_render::Viewport;
use game_render_skia::SkiaCanvas;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, Touch, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{ModifiersState, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::app::{App, Request};
use crate::audio::GameAudio;
use crate::devices::Gamepads;
use crate::input::keyboard::Modifiers;
use crate::input::pointer::MOUSE;
use crate::main_loop::frame_interval;
use crate::pixels::{drawn_size, scale_divisor, scale_to_0rgb};
use crate::settings::SettingsStore;

pub const TITLE: &str = "Anubis MUST Paint the Wall";
/// The window's size at the start, and the least it can be made, in logical pixels.
const INITIAL_SIZE: LogicalSize<f64> = LogicalSize::new(1280.0, 720.0);
const MINIMUM_SIZE: LogicalSize<f64> = LogicalSize::new(400.0, 225.0);
/// How long a frame lasts while the window has no focus or is hidden.
const INACTIVE_FRAME_INTERVAL: Duration = Duration::from_millis(100);

/// How the app starts.
pub struct Options {
    pub full_screen: bool,
}

/// Opens the window and plays until it is closed.
pub fn run(options: Options, audio: Box<dyn GameAudio>) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut desktop = Desktop::new(options, audio);
    event_loop.run_app(&mut desktop)?;
    match desktop.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The window and what draws into it; created once the event loop runs.
struct View {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    /// The frame, drawn at the window's size or a whole fraction of it (see `pixels.rs`).
    canvas: SkiaCanvas,
    /// The window's size, in physical pixels.
    size: PhysicalSize<u32>,
    /// How long a frame lasts on the window's screen.
    frame_interval: Duration,
}

struct Desktop {
    app: App,
    start: Instant,
    gamepads: Gamepads,
    clipboard: Option<arboard::Clipboard>,
    options: Options,
    view: Option<View>,
    modifiers: ModifiersState,
    /// Where the mouse is, in physical pixels.
    cursor: PhysicalPosition<f64>,
    focused: bool,
    had_focus: bool,
    occluded: bool,
    next_frame: Instant,
    /// Why the app stopped, if it failed.
    error: Option<Box<dyn Error>>,
}

/// A random seed for the game, from the system; from the clock if that fails.
fn random_seed() -> u64 {
    getrandom::u64().unwrap_or_else(|_| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64)
    })
}

impl Desktop {
    fn new(options: Options, audio: Box<dyn GameAudio>) -> Self {
        let clipboard = arboard::Clipboard::new().ok();
        let start = Instant::now();
        Self {
            app: App::new(
                random_seed(),
                SettingsStore::for_platform(),
                audio,
                clipboard.is_some(),
                0.0,
            ),
            start,
            gamepads: Gamepads::new(),
            clipboard,
            options,
            view: None,
            modifiers: ModifiersState::default(),
            cursor: PhysicalPosition::default(),
            focused: true,
            had_focus: false,
            occluded: false,
            next_frame: start,
            error: None,
        }
    }

    /// Milliseconds since the start.
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }

    fn open_window(&mut self, event_loop: &ActiveEventLoop) -> Result<View, Box<dyn Error>> {
        let full_screen = self
            .options
            .full_screen
            .then_some(Fullscreen::Borderless(None));
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_inner_size(INITIAL_SIZE)
            .with_min_inner_size(MINIMUM_SIZE)
            .with_fullscreen(full_screen);
        // On Windows, the icon built into the .exe (build.rs), also in the title bar and
        // the taskbar; elsewhere the desktop file (Linux) or the app bundle (macOS) has it.
        #[cfg(windows)]
        let attributes = {
            use winit::platform::windows::IconExtWindows;
            use winit::window::Icon;
            attributes.with_window_icon(Icon::from_resource(1, None).ok())
        };
        let window = Rc::new(event_loop.create_window(attributes)?);
        let context = Context::new(Rc::clone(&window))?;
        let surface = Surface::new(&context, Rc::clone(&window))?;
        let size = window.inner_size();
        let (width, height) = drawn_size(size.width.max(1), size.height.max(1));
        let canvas = SkiaCanvas::new(width, height).ok_or("the window has no size")?;
        let millihertz = window
            .current_monitor()
            .and_then(|monitor| monitor.refresh_rate_millihertz());
        let frame_interval = Duration::from_secs_f64(frame_interval(millihertz) / 1000.0);
        Ok(View {
            window,
            surface,
            canvas,
            size,
            frame_interval,
        })
    }

    /// A position in the window (physical pixels) in view coordinates.
    fn to_view(&self, position: PhysicalPosition<f64>) -> (f64, f64) {
        let Some(view) = &self.view else {
            return (position.x, position.y);
        };
        let (width, height) = (view.canvas.width(), view.canvas.height());
        let divisor = f64::from(scale_divisor(view.size.width, view.size.height));
        Viewport::fit(f64::from(width), f64::from(height))
            .to_view(position.x / divisor, position.y / divisor)
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        if let Some(view) = &mut self.view
            && size.width > 0
            && size.height > 0
            && size != view.size
        {
            view.size = size;
            let (width, height) = drawn_size(size.width, size.height);
            view.canvas.resize(width, height);
            view.window.request_redraw();
        }
    }

    /// One frame: advance the game, draw it and show it.
    fn redraw(&mut self) -> Result<(), Box<dyn Error>> {
        let now = self.now();
        let gamepads = self.gamepads.poll();
        self.app.frame(now, &gamepads);
        let Some(view) = &mut self.view else {
            return Ok(());
        };
        let (width, height) = (view.canvas.width(), view.canvas.height());
        self.app.draw(&mut view.canvas, width, height);
        let size = view.size;
        let (Some(surface_width), Some(surface_height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };
        view.surface.resize(surface_width, surface_height)?;
        let mut buffer = view.surface.buffer_mut()?;
        let divisor = scale_divisor(size.width, size.height);
        let pixels = view.canvas.pixmap().data();
        scale_to_0rgb(pixels, width, divisor, &mut buffer, size.width);
        view.window.pre_present_notify();
        buffer.present()?;
        Ok(())
    }

    /// Does what the app asked the platform to do.
    fn carry_out_requests(&mut self) {
        for request in self.app.take_requests() {
            match request {
                Request::ToggleFullScreen => {
                    if let Some(view) = &self.view {
                        let full_screen = match view.window.fullscreen() {
                            Some(_) => None,
                            None => Some(Fullscreen::Borderless(None)),
                        };
                        view.window.set_fullscreen(full_screen);
                    }
                }
                Request::Copy(text) => {
                    let copied = self
                        .clipboard
                        .as_mut()
                        .is_some_and(|clipboard| clipboard.set_text(text).is_ok());
                    if copied {
                        self.app.copied();
                    }
                }
                Request::Rumble(rumble) => self.gamepads.rumble(rumble),
            }
        }
    }

    fn modifiers(&self) -> Modifiers {
        Modifiers {
            shift: self.modifiers.shift_key(),
            shortcut: self.modifiers.control_key()
                || self.modifiers.alt_key()
                || self.modifiers.super_key(),
        }
    }

    fn touch(&mut self, touch: Touch) {
        let position = self.to_view(touch.location);
        match touch.phase {
            TouchPhase::Started => {
                self.app.press(touch.id, position);
            }
            TouchPhase::Moved => self.app.move_to(touch.id, position),
            TouchPhase::Ended => self.app.release(touch.id, position),
            TouchPhase::Cancelled => self.app.cancel(touch.id),
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.error = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for Desktop {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match self.open_window(event_loop) {
            Ok(view) => {
                view.window.request_redraw();
                self.view = Some(view);
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size),
            // Some systems report the focus as lost before the window ever had it; only losing
            // it later pauses.
            WindowEvent::Focused(false) if !self.had_focus => {}
            WindowEvent::Focused(focused) => {
                self.had_focus |= focused;
                self.focused = focused;
                self.app.set_active(self.focused && !self.occluded);
            }
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                self.app.set_active(self.focused && !self.occluded);
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            self.app.key_down(code, event.repeat, self.modifiers());
                        }
                        ElementState::Released => self.app.key_up(code),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = position;
                let position = self.to_view(position);
                self.app.move_to(MOUSE, position);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let position = self.to_view(self.cursor);
                match state {
                    ElementState::Pressed => {
                        self.app.press(MOUSE, position);
                    }
                    ElementState::Released => self.app.release(MOUSE, position),
                }
            }
            WindowEvent::Touch(touch) => self.touch(touch),
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.redraw() {
                    self.fail(event_loop, error);
                }
            }
            _ => {}
        }
        self.carry_out_requests();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(view) = &self.view else {
            return;
        };
        let now = Instant::now();
        if now >= self.next_frame {
            view.window.request_redraw();
            // Away from the window, the game is paused: a few frames a second are enough
            // (for a gamepad's Start, which resumes it).
            let interval = if self.app.is_active() {
                view.frame_interval
            } else {
                INACTIVE_FRAME_INTERVAL
            };
            // The next frame one interval later; after a stall, one interval from now.
            self.next_frame = (self.next_frame + interval).max(now);
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.gamepads.rumble(crate::haptics::Rumble::Stop);
    }
}
