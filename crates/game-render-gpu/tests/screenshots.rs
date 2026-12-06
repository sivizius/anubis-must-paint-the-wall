//! Screenshot tests on the GPU: the same states of the game as the tiny-skia
//! backend's screenshot tests, drawn by vello, read back, and compared with that
//! backend's reference images (`crates/game-render-skia/tests/reference/`).
//!
//! They need a GPU or a software renderer, so they are ignored by default. Run
//! them with Mesa's lavapipe (Vulkan on the CPU) from nixpkgs, as described in
//! `docs/gpu-rendering.md`:
//!
//! ```sh
//! cargo test --package game-render-gpu --test screenshots -- --ignored
//! ```
//!
//! A failing test saves what it drew next to the build output (the path is in
//! the message), to compare it with the reference.

use std::io::Cursor;
use std::path::PathBuf;

use game_core::layout::WALL;
use game_core::{CatState, Game, Input, PlayerState, VIEW_HEIGHT, VIEW_WIDTH};
use game_render::{GameRenderer, Overlay, Viewport, begin_frame};
use game_render_gpu::GpuRenderer;

/// The size of the references: the view at its natural size.
const WIDTH: u32 = VIEW_WIDTH as u32;
const HEIGHT: u32 = VIEW_HEIGHT as u32;

/// One frame at 60 frames per second.
const FRAME: f64 = 1.0 / 60.0;

/// How far a colour channel may stray from the reference (out of 255): as for
/// tiny-skia, plus a little for vello's different anti-aliasing and gradients.
const CHANNEL_TOLERANCE: u8 = 12;
/// The share of pixels that may stray further, along the edges of shapes and
/// text (vello and tiny-skia cover the pixels of an edge a little differently).
const MAX_DIFFERING_SHARE: f64 = 0.01;

/// Draws one frame of `game` at the reference size on the GPU, as RGB bytes.
fn render(renderer: &mut GpuRenderer, game: &Game, overlay: &Overlay) -> Vec<u8> {
    let canvas = renderer.begin_frame();
    let viewport = Viewport::fit(f64::from(WIDTH), f64::from(HEIGHT));
    begin_frame(canvas, &viewport, f64::from(WIDTH), f64::from(HEIGHT));
    let overlay = Overlay {
        paint_layer_changed: true,
        ..*overlay
    };
    GameRenderer::new().draw(canvas, game, &overlay);
    renderer.render().expect("the frame is drawn");
    let rgba = renderer.read_pixels().expect("the frame is read back");
    // Every frame starts with an opaque background, so straight RGB is all there is.
    let (pixels, _) = rgba.as_chunks::<4>();
    pixels
        .iter()
        .flat_map(|&[red, green, blue, _]| [red, green, blue])
        .collect()
}

fn renderer() -> GpuRenderer {
    let renderer = GpuRenderer::offscreen(WIDTH, HEIGHT).unwrap_or_else(|error| {
        panic!("{error}; see docs/gpu-rendering.md for running these tests on a software renderer")
    });
    let info = renderer.gpu().adapter_info();
    eprintln!(
        "drawing on {} ({:?}, {})",
        info.name, info.backend, info.driver_info
    );
    renderer
}

fn reference_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../game-render-skia/tests/reference")
        .join(format!("{name}.png"))
}

fn encode_png(rgb: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("a PNG header");
    writer.write_image_data(rgb).expect("PNG data");
    writer.finish().expect("a whole PNG");
    bytes
}

fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .expect("a PNG");
    let mut rgb = vec![0; reader.output_buffer_size().expect("a sensible size")];
    let info = reader.next_frame(&mut rgb).expect("PNG data");
    assert_eq!(info.color_type, png::ColorType::Rgb, "references are RGB");
    rgb.truncate(info.buffer_size());
    (info.width, info.height, rgb)
}

/// The share of pixels that differ by more than the tolerance in any channel.
fn differing_share(actual: &[u8], expected: &[u8]) -> f64 {
    let (actual, _) = actual.as_chunks::<3>();
    let (expected, _) = expected.as_chunks::<3>();
    let differing = actual
        .iter()
        .zip(expected)
        .filter(|(a, e)| {
            a.iter()
                .zip(*e)
                .any(|(a, e)| a.abs_diff(*e) > CHANNEL_TOLERANCE)
        })
        .count();
    differing as f64 / actual.len() as f64
}

/// Compares a frame drawn on the GPU with the tiny-skia backend's reference.
fn assert_looks_like_reference(name: &str, game: &Game, overlay: &Overlay) {
    let actual = render(&mut renderer(), game, overlay);
    let path = reference_path(name);
    let reference = std::fs::read(&path)
        .unwrap_or_else(|error| panic!("no reference at {} ({error})", path.display()));
    let (width, height, expected) = decode_png(&reference);
    assert_eq!((width, height), (WIDTH, HEIGHT), "the reference's size");
    let share = differing_share(&actual, &expected);
    let saved = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gpu-{name}.png"));
    std::fs::write(&saved, encode_png(&actual)).expect("the frame is saved");
    let percent = share * 100.0;
    eprintln!(
        "{name}: {percent:.3} % of the pixels differ (drawn: {})",
        saved.display()
    );
    assert!(
        share <= MAX_DIFFERING_SHARE,
        "{name}: {percent:.2} % of the pixels differ from {} (drawn: {})",
        path.display(),
        saved.display()
    );
}

/// Advances the game by `frames` with the same input.
fn step(game: &mut Game, input: &Input, frames: usize) {
    for _ in 0..frames {
        game.update(FRAME, input);
    }
}

fn seconds(duration: f64) -> usize {
    (duration / FRAME).round() as usize
}

/// A game in which the cat sleeps until told otherwise.
fn game_with_cat_asleep() -> Game {
    let mut game = Game::new(1);
    game.cat_mut().sleep_timer = f64::INFINITY;
    game
}

/// Anubis has just picked up the cat, away from its bed.
fn game_carrying_the_cat() -> Game {
    let mut game = Game::new(1);
    game.player_mut().x = 300.0;
    game.cat_mut().sleep_timer = 0.0;
    for _ in 0..seconds(10.0) {
        if game.cat().state == CatState::Carried {
            break;
        }
        step(&mut game, &Input::default(), 1);
    }
    assert_eq!(game.cat().state, CatState::Carried);
    game
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn the_start_of_the_day() {
    let mut game = Game::new(1);
    step(&mut game, &Input::default(), 1);
    assert_looks_like_reference("start-of-the-day", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn painting_from_the_ladder() {
    let mut game = game_with_cat_asleep();
    game.set_elapsed(0.3 * game.config().day_length);
    let centre = game.ladder().centre();
    game.player_mut().x = centre;
    let climbing = Input {
        up: true,
        ..Input::default()
    };
    step(&mut game, &climbing, seconds(1.0));
    let painting = Input {
        action: true,
        ..Input::default()
    };
    step(&mut game, &painting, seconds(1.5));
    assert_eq!(game.player().state, PlayerState::Climbing);
    let overlay = Overlay {
        action_held: true,
        ..Overlay::default()
    };
    assert_looks_like_reference("painting-from-the-ladder", &game, &overlay);
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn carrying_the_cat() {
    let game = game_carrying_the_cat();
    assert_looks_like_reference("carrying-the-cat", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn petting_the_cat() {
    let mut game = game_carrying_the_cat();
    step(&mut game, &Input::default(), seconds(31.0));
    assert_eq!(game.player().state, PlayerState::PettingCat);
    assert_looks_like_reference("petting-the-cat", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn night() {
    let mut game = game_with_cat_asleep();
    game.set_elapsed(0.92 * game.config().day_length);
    step(&mut game, &Input::default(), 1);
    assert_looks_like_reference("night", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn the_end_screen_when_night_falls() {
    let mut game = game_with_cat_asleep();
    game.set_elapsed(game.config().day_length);
    step(&mut game, &Input::default(), 1);
    assert_eq!(game.outcome(), Some(game_core::Outcome::Night));
    assert_looks_like_reference("end-night", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn the_end_screen_when_the_wall_is_painted() {
    let mut game = game_with_cat_asleep();
    game.set_elapsed(0.5 * game.config().day_length);
    let config = game.config_mut();
    config.brush_radius = 1000.0;
    config.paint_coat_rate = 1000.0;
    let painting = Input {
        action: true,
        ..Input::default()
    };
    step(&mut game, &painting, 10);
    assert_eq!(game.outcome(), Some(game_core::Outcome::Won));
    assert_looks_like_reference("end-won", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn the_end_screen_when_the_cat_knocks_over_the_bucket() {
    let mut game = Game::new(1);
    game.player_mut().x = WALL.x + 15.0;
    game.cat_mut().sleep_timer = 0.0;
    step(&mut game, &Input::default(), seconds(6.0));
    assert_eq!(game.outcome(), Some(game_core::Outcome::Bucket));
    assert_looks_like_reference("end-bucket", &game, &Overlay::default());
}

#[test]
#[ignore = "needs a GPU or a software renderer, see docs/gpu-rendering.md"]
fn the_pause_screen() {
    let mut game = game_with_cat_asleep();
    game.set_elapsed(0.6 * game.config().day_length);
    game.pause();
    assert_looks_like_reference("paused", &game, &Overlay::default());
}

#[test]
fn the_comparison_tolerates_small_differences_only() {
    let reference = [100, 100, 100, 50, 50, 50];
    assert_eq!(
        differing_share(&[112, 88, 100, 50, 50, 62], &reference),
        0.0
    );
    assert_eq!(
        differing_share(&[100, 100, 100, 50, 50, 63], &reference),
        0.5
    );
}
