//! Records the gameplay animation of Anubis MUST Paint the Wall, which the
//! README shows: a scripted [`demo`] on `game-core`, each frame drawn by
//! `game-render` on the tiny-skia canvas, encoded as an animated, lossless
//! [`webp`] (see issue #69). No browser and no image tools are needed.
//!
//! ```sh
//! cargo run --release --package gameplay-recorder -- dist/gameplay.webp
//! ```

pub mod demo;
pub mod webp;

use std::time::{Duration, Instant};

use game_core::{VIEW_HEIGHT, VIEW_WIDTH};
use game_render::{GameRenderer, Overlay, Viewport, begin_frame, palette};
use game_render_skia::SkiaCanvas;
use image_webp::EncodingError;

use crate::demo::{Demo, STEPS_PER_SECOND, TimedOut};
use crate::webp::AnimationEncoder;

/// The README's animation: 640 pixels wide (the view is 800 × 450), at 30
/// frames per second. That is twice the old GIF's frame rate, at 3.3 MB instead
/// of its 4.0 MB; 60 frames per second would take 4.7 MB, for motion that
/// hardly looks smoother at this size.
pub const DEFAULT_WIDTH: u32 = 640;
pub const DEFAULT_FPS: u32 = 30;

/// The animation's background (the letterbox colour), for players that show it.
const BACKGROUND: [u8; 4] = [
    palette::BACKGROUND.r,
    palette::BACKGROUND.g,
    palette::BACKGROUND.b,
    0xff,
];

/// How to record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Width of the animation in pixels; the height follows from the view's 16 : 9.
    pub width: u32,
    /// Frames per second; must divide the game's 60 steps per second.
    pub fps: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            fps: DEFAULT_FPS,
        }
    }
}

impl Settings {
    /// The height of the animation, in pixels: the view's aspect ratio, rounded to even.
    pub fn height(&self) -> u32 {
        let height = f64::from(self.width) * VIEW_HEIGHT / VIEW_WIDTH;
        (height / 2.0).round() as u32 * 2
    }
}

/// Why a recording failed.
#[derive(Debug)]
pub enum Error {
    /// The frame rate doesn't divide 60, or the size is unusable.
    Settings(String),
    Demo(TimedOut),
    Encoding(EncodingError),
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Settings(message) => formatter.write_str(message),
            Self::Demo(error) => error.fmt(formatter),
            Self::Encoding(error) => write!(formatter, "encoding failed: {error}"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {}

impl From<TimedOut> for Error {
    fn from(error: TimedOut) -> Self {
        Self::Demo(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<EncodingError> for Error {
    fn from(error: EncodingError) -> Self {
        Self::Encoding(error)
    }
}

/// A recorded animation, ready to write.
#[derive(Debug)]
pub struct Recording {
    pub encoder: AnimationEncoder,
    /// Frames drawn, including those like the one before.
    pub frames_drawn: usize,
    /// Length of the demo.
    pub length: Duration,
    /// Time spent drawing and encoding.
    pub drawing_time: Duration,
    pub encoding_time: Duration,
}

impl Recording {
    /// Writes the animated WebP.
    pub fn write(&self, writer: impl std::io::Write) -> std::io::Result<()> {
        self.encoder.write(writer, BACKGROUND)
    }
}

/// The duration of frame `index` at `fps`, in whole milliseconds, so that the
/// frames add up to the right time (at 30 fps: 33, 34, 33, 33, 34, 33, …).
pub fn frame_duration(index: u32, fps: u32) -> u32 {
    let end_of = |frame: u32| (u64::from(frame) * 1000 + u64::from(fps) / 2) / u64::from(fps);
    (end_of(index + 1) - end_of(index)) as u32
}

/// Plays the demo and records it.
pub fn record(settings: Settings) -> Result<Recording, Error> {
    record_each(settings, |_, _| Ok(()))
}

/// Plays the demo and records it, handing each frame drawn (its index and its
/// RGBA pixels) to `on_frame` as well, e.g. to save it as an image.
pub fn record_each(
    settings: Settings,
    mut on_frame: impl FnMut(u32, &[u8]) -> std::io::Result<()>,
) -> Result<Recording, Error> {
    if settings.fps == 0 || !STEPS_PER_SECOND.is_multiple_of(settings.fps) {
        return Err(Error::Settings(format!(
            "the frame rate must divide {STEPS_PER_SECOND}, not {}",
            settings.fps
        )));
    }
    let steps_per_frame = STEPS_PER_SECOND / settings.fps;
    let (width, height) = (settings.width, settings.height());
    let mut canvas = SkiaCanvas::new(width, height)
        .filter(|_| width <= 16384)
        .ok_or_else(|| Error::Settings(format!("cannot draw {width} × {height} pixels")))?;
    let viewport = Viewport::fit(f64::from(width), f64::from(height));
    let mut renderer = GameRenderer::new();
    let mut encoder = AnimationEncoder::new(width, height);
    let mut demo = Demo::new();
    let (mut drawing_time, mut encoding_time) = (Duration::ZERO, Duration::ZERO);
    let mut frames_drawn = 0;

    // The first step is drawn, then every `steps_per_frame`th, as the browser did.
    while demo.advance()? {
        if !(demo.steps() - 1).is_multiple_of(steps_per_frame) {
            continue;
        }
        let start = Instant::now();
        let overlay = Overlay {
            paint_layer_changed: demo.game_mut().take_paint_layer_dirty(),
            action_held: demo.input().action,
            ..Overlay::default()
        };
        begin_frame(&mut canvas, &viewport, f64::from(width), f64::from(height));
        renderer.draw(&mut canvas, demo.game(), &overlay);
        drawing_time += start.elapsed();
        // Every frame starts with an opaque background, so the premultiplied pixels are plain RGBA.
        let pixels = canvas.pixmap().data();
        on_frame(frames_drawn, pixels)?;
        let start = Instant::now();
        encoder.add_frame(pixels, frame_duration(frames_drawn, settings.fps))?;
        encoding_time += start.elapsed();
        frames_drawn += 1;
    }
    Ok(Recording {
        encoder,
        frames_drawn: frames_drawn as usize,
        length: Duration::from_secs_f64(f64::from(demo.steps()) / f64::from(STEPS_PER_SECOND)),
        drawing_time,
        encoding_time,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_durations_add_up() {
        let durations: Vec<_> = (0..6).map(|index| frame_duration(index, 30)).collect();
        assert_eq!(durations, [33, 34, 33, 33, 34, 33]);
        let second: u32 = (0..60).map(|index| frame_duration(index, 60)).sum();
        assert_eq!(second, 1000);
        assert_eq!(frame_duration(0, 15), 67);
    }

    #[test]
    fn keeps_the_aspect_ratio() {
        assert_eq!(Settings::default().height(), 360);
        let small = Settings {
            width: 100,
            fps: 30,
        };
        assert_eq!(small.height(), 56);
    }

    #[test]
    fn refuses_frame_rates_that_do_not_divide_the_steps() {
        let error = record(Settings { width: 64, fps: 25 }).expect_err("25 doesn't divide 60");
        assert_eq!(error.to_string(), "the frame rate must divide 60, not 25");
        assert!(record(Settings { width: 64, fps: 0 }).is_err());
        let error = record(Settings { width: 0, fps: 30 }).expect_err("nothing to draw");
        assert_eq!(error.to_string(), "cannot draw 0 × 0 pixels");
    }
}
