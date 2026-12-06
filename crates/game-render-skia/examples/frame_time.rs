//! Measures how long the tiny-skia canvas takes to draw a frame of the game,
//! at the view's own size and at full HD (the view scaled up):
//!
//! ```sh
//! cargo run --profile fast --package game-render-skia --example frame_time
//! ```

use std::time::{Duration, Instant};

use game_core::{Game, Input};
use game_render::{GameRenderer, Overlay, Viewport, begin_frame};
use game_render_skia::SkiaCanvas;

/// Times of day to measure (as a share of the day): bright, and dark with the torches lit.
const TIMES_OF_DAY: [(&str, f64); 2] = [("morning", 0.3), ("night", 0.92)];
/// Window sizes to measure, in pixels.
const SIZES: [(u32, u32); 3] = [(800, 450), (1280, 720), (1920, 1080)];
/// Frames drawn before measuring, and measured.
const WARM_UP_FRAMES: usize = 30;
const MEASURED_FRAMES: usize = 300;
/// The time a frame may take at 60 frames per second.
const FRAME_BUDGET: Duration = Duration::from_micros(16_667);
const FRAME: f64 = 1.0 / 60.0;

fn main() {
    for (time_name, day_share) in TIMES_OF_DAY {
        for (width, height) in SIZES {
            let times = measure(width, height, day_share);
            let median = times[times.len() / 2];
            let slowest = times[times.len() - 1];
            let share_of_budget = median.as_secs_f64() / FRAME_BUDGET.as_secs_f64() * 100.0;
            let median = milliseconds(median);
            let slowest = milliseconds(slowest);
            println!(
                "{time_name:<8} {width:>4} × {height:<4}  median {median:>6.2} ms, \
                  slowest {slowest:>6.2} ms ({share_of_budget:.0} % of a frame at 60 fps)",
            );
        }
    }
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// The times of drawing frames of a game in which Anubis paints, sorted.
fn measure(width: u32, height: u32, day_share: f64) -> Vec<Duration> {
    let mut game = Game::new(1);
    game.cat_mut().sleep_timer = f64::INFINITY;
    game.set_elapsed(day_share * game.config().day_length);
    let painting = Input {
        action: true,
        right: true,
        ..Input::default()
    };
    let mut canvas = SkiaCanvas::new(width, height).expect("a canvas");
    let mut renderer = GameRenderer::new();
    let viewport = Viewport::fit(f64::from(width), f64::from(height));
    let mut times = Vec::with_capacity(MEASURED_FRAMES);
    for frame in 0..WARM_UP_FRAMES + MEASURED_FRAMES {
        game.update(FRAME, &painting);
        let overlay = Overlay {
            paint_layer_changed: game.take_paint_layer_dirty(),
            action_held: true,
            ..Overlay::default()
        };
        let start = Instant::now();
        begin_frame(&mut canvas, &viewport, f64::from(width), f64::from(height));
        renderer.draw(&mut canvas, &game, &overlay);
        if frame >= WARM_UP_FRAMES {
            times.push(start.elapsed());
        }
    }
    times.sort();
    times
}
