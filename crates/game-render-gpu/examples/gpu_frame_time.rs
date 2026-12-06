//! Measures how long a frame of the game takes on the GPU (vello on wgpu) and on
//! the CPU (tiny-skia), at typical window sizes:
//!
//! ```sh
//! cargo run --profile fast --package game-render-gpu --example gpu_frame_time
//! cargo run --profile fast --package game-render-gpu --example gpu_frame_time -- --frames 100 --gpu-only
//! ```
//!
//! For each size it prints the median and slowest frame, from the first drawing
//! call until the GPU has finished (for vello: recording the scene on the CPU,
//! then drawing it on the GPU), and the processor time the whole process spent
//! per frame (all threads, including the graphics driver's; Linux only). On a
//! software adapter such as Mesa's llvmpipe, the "GPU" is the CPU, so its
//! numbers say nothing about a real GPU.

use std::time::{Duration, Instant};

use game_core::{Game, Input};
use game_render::{Canvas, GameRenderer, Overlay, Viewport, begin_frame};
use game_render_gpu::GpuRenderer;
use game_render_skia::SkiaCanvas;

/// Times of day to measure (as a share of the day): bright, and dark with the torches lit.
const TIMES_OF_DAY: [(&str, f64); 2] = [("morning", 0.3), ("night", 0.92)];
/// Window sizes to measure, in pixels: the view, HD, full HD and 4K.
const SIZES: [(u32, u32); 4] = [(800, 450), (1280, 720), (1920, 1080), (3840, 2160)];
/// Frames drawn before measuring, and measured (unless `--frames` says otherwise).
const WARM_UP_FRAMES: usize = 30;
const MEASURED_FRAMES: usize = 300;
/// The time a frame may take at 60 frames per second.
const FRAME_BUDGET: Duration = Duration::from_micros(16_667);
const FRAME: f64 = 1.0 / 60.0;
/// How often the kernel counts processor time (`CLK_TCK`, 100 on Linux).
const CLOCK_TICKS_PER_SECOND: f64 = 100.0;

/// The times of one run, and the processor time per frame.
struct Measurement {
    /// Sorted.
    times: Vec<Duration>,
    /// Recording the scene, and handing it to the GPU (vello only), sorted.
    recording: Vec<Duration>,
    submitting: Vec<Duration>,
    cpu_per_frame: Option<Duration>,
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let frames = arguments
        .iter()
        .position(|argument| argument == "--frames")
        .and_then(|i| arguments.get(i + 1)?.parse().ok())
        .unwrap_or(MEASURED_FRAMES);
    let gpu_only = arguments.iter().any(|argument| argument == "--gpu-only");

    let start = Instant::now();
    let mut gpu = match GpuRenderer::offscreen(SIZES[0].0, SIZES[0].1) {
        Ok(renderer) => Some(renderer),
        Err(error) => {
            println!("No GPU ({error}); measuring tiny-skia only.");
            None
        }
    };
    if let Some(renderer) = &gpu {
        let info = renderer.gpu().adapter_info();
        println!(
            "GPU: {} ({:?}, {:?}, {}), set up in {:.0} ms",
            info.name,
            info.device_type,
            info.backend,
            info.driver_info,
            milliseconds(start.elapsed())
        );
        if renderer.gpu().is_software() {
            println!("This is a software renderer: the GPU numbers are not representative.");
        }
    }
    println!("{frames} frames per run, after {WARM_UP_FRAMES} to warm up\n");

    for (time_name, day_share) in TIMES_OF_DAY {
        for (width, height) in SIZES {
            if !gpu_only {
                let mut canvas = SkiaCanvas::new(width, height).expect("a canvas");
                let measurement = measure(width, height, day_share, frames, |draw| {
                    draw(&mut canvas);
                    (Duration::ZERO, Duration::ZERO)
                });
                report("tiny-skia", time_name, width, height, &measurement);
            }
            if let Some(renderer) = &mut gpu {
                renderer.resize(width, height);
                let measurement = measure(width, height, day_share, frames, |draw| {
                    let start = Instant::now();
                    draw(renderer.begin_frame());
                    let recording = start.elapsed();
                    renderer.render().expect("the frame is drawn");
                    let submitting = start.elapsed();
                    renderer.gpu().wait();
                    (recording, submitting)
                });
                report("vello", time_name, width, height, &measurement);
            }
        }
    }
}

fn report(backend: &str, time_name: &str, width: u32, height: u32, measurement: &Measurement) {
    let times = &measurement.times;
    let median = times[times.len() / 2];
    let slowest = times[times.len() - 1];
    let share_of_budget = median.as_secs_f64() / FRAME_BUDGET.as_secs_f64() * 100.0;
    let cpu = measurement.cpu_per_frame.map_or_else(
        || "n/a".to_owned(),
        |cpu| format!("{:.2} ms", milliseconds(cpu)),
    );
    let Measurement {
        recording,
        submitting,
        ..
    } = measurement;
    let recording = if submitting.iter().all(Duration::is_zero) {
        String::new()
    } else {
        let recorded = milliseconds(recording[recording.len() / 2]);
        let submitted = milliseconds(submitting[submitting.len() / 2]);
        format!(", recorded in {recorded:.2} ms and submitted after {submitted:.2} ms")
    };
    println!(
        "{backend:<9} {time_name:<8} {width:>4} × {height:<4}  median {:>7.2} ms, slowest {:>7.2} ms \
          ({share_of_budget:>3.0} % of a frame at 60 fps), CPU {cpu} per frame{recording}",
        milliseconds(median),
        milliseconds(slowest),
    );
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// Draws frames of a game in which Anubis paints; `frame` draws one, with the
/// drawing it is given, until it is finished, and returns how long recording and
/// submitting took (for the GPU).
fn measure(
    width: u32,
    height: u32,
    day_share: f64,
    frames: usize,
    mut frame: impl FnMut(&mut dyn FnMut(&mut dyn Canvas)) -> (Duration, Duration),
) -> Measurement {
    let mut game = Game::new(1);
    game.cat_mut().sleep_timer = f64::INFINITY;
    game.set_elapsed(day_share * game.config().day_length);
    let painting = Input {
        action: true,
        right: true,
        ..Input::default()
    };
    let mut renderer = GameRenderer::new();
    let viewport = Viewport::fit(f64::from(width), f64::from(height));
    let mut times = Vec::with_capacity(frames);
    let mut recording = Vec::with_capacity(frames);
    let mut submitting = Vec::with_capacity(frames);
    let mut cpu_at_start = None;
    for index in 0..WARM_UP_FRAMES + frames {
        if index == WARM_UP_FRAMES {
            cpu_at_start = processor_time();
        }
        game.update(FRAME, &painting);
        let overlay = Overlay {
            paint_layer_changed: game.take_paint_layer_dirty(),
            action_held: true,
            ..Overlay::default()
        };
        let start = Instant::now();
        let (recorded, submitted) = frame(&mut |canvas| {
            begin_frame(canvas, &viewport, f64::from(width), f64::from(height));
            renderer.draw(canvas, &game, &overlay);
        });
        if index >= WARM_UP_FRAMES {
            times.push(start.elapsed());
            recording.push(recorded);
            submitting.push(submitted);
        }
    }
    let cpu_per_frame = cpu_at_start
        .zip(processor_time())
        .map(|(start, end)| end.saturating_sub(start) / frames as u32);
    times.sort();
    recording.sort();
    submitting.sort();
    Measurement {
        times,
        recording,
        submitting,
        cpu_per_frame,
    }
}

/// The processor time this process has used so far, in all its threads; `None`
/// where `/proc` is missing (anywhere but Linux).
fn processor_time() -> Option<Duration> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The fields after the command's name, which is in parentheses: utime and
    // stime are the 12th and 13th of them, in clock ticks.
    let after_name = &stat[stat.rfind(')')? + 2..];
    let mut fields = after_name.split(' ').skip(11);
    let user: f64 = fields.next()?.parse().ok()?;
    let system: f64 = fields.next()?.parse().ok()?;
    Some(Duration::from_secs_f64(
        (user + system) / CLOCK_TICKS_PER_SECOND,
    ))
}
