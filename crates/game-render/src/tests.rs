//! Tests of the scenery, drawn on a recording canvas.

use game_core::day::{sky_at, sun_position};
use game_core::layout::{HORIZON_Y, Rect, WALL, WINDOWS};

use crate::canvas::{Composite, Paint};
use crate::mock::{Draw, DrawKind, MockCanvas};
use crate::outside::{STAR_COUNT, SUN_RADIUS};
use crate::palette::WHITE;
use crate::room::window_in_view;
use crate::{RgbaImage, Scene, draw_room, draw_room_lighting, draw_wall};

/// Times of day to check: from before dawn to deep night.
fn times_of_day() -> impl Iterator<Item = f64> {
    (0..=100).map(|step| f64::from(step) / 100.0)
}

fn scene_at(day_progress: f64) -> Scene {
    Scene {
        day_progress,
        scene_time: day_progress * 300.0,
        sun_glow: 0.0,
    }
}

fn draw_scenery(scene: &Scene) -> MockCanvas {
    let mut canvas = MockCanvas::new();
    draw_room(&mut canvas, scene, None);
    draw_room_lighting(&mut canvas, scene);
    canvas
}

fn windows_in_view() -> impl Iterator<Item = Rect> {
    WINDOWS.iter().map(window_in_view)
}

fn contains(outer: Rect, inner: Rect) -> bool {
    const EPSILON: f64 = 1e-9;
    inner.x >= outer.x - EPSILON
        && inner.y >= outer.y - EPSILON
        && inner.right() <= outer.right() + EPSILON
        && inner.bottom() <= outer.bottom() + EPSILON
}

fn grown(rect: Rect, by: f64) -> Rect {
    Rect::new(
        rect.x - by,
        rect.y - by,
        rect.width + 2.0 * by,
        rect.height + 2.0 * by,
    )
}

/// A sun disc seen through a window: a filled circle of the sun's size, centred inside the clip.
fn is_visible_sun(draw: &Draw) -> bool {
    let Some(clip) = draw.clip else {
        return false;
    };
    draw.kind == DrawKind::Fill
        && draw
            .circles
            .iter()
            .any(|&(x, y, radius)| radius == SUN_RADIUS && clip.contains(x, y))
}

/// A star: a small, translucent white square in the sky.
fn is_star(draw: &Draw) -> bool {
    matches!(draw.paint, Paint::Colour(colour) if colour.rgb == WHITE && colour.alpha < 1.0)
        && draw.kind == DrawKind::FillRect
        && draw.bounds.bottom() < HORIZON_Y
}

#[test]
fn the_sun_is_seen_at_most_once() {
    let mut days_with_sun = 0;
    for t in times_of_day() {
        let canvas = draw_scenery(&scene_at(t));
        let suns = canvas
            .draws
            .iter()
            .filter(|draw| is_visible_sun(draw))
            .count();
        assert!(suns <= 1, "{suns} suns at {t}");
        if suns == 1 {
            days_with_sun += 1;
            assert!(sun_position(t).is_some(), "a sun at night ({t})");
        }
    }
    assert!(
        days_with_sun > 0,
        "the sun shows through a window at some time"
    );
}

#[test]
fn the_view_is_drawn_only_inside_the_windows() {
    for t in [0.0, 0.07, 0.3, 0.5, 0.78, 0.95] {
        let mut canvas = MockCanvas::new();
        draw_wall(&mut canvas, &scene_at(t), None);
        let (clipped, unclipped): (Vec<_>, Vec<_>) =
            canvas.draws.iter().partition(|draw| draw.clip.is_some());
        assert!(!clipped.is_empty());
        for draw in clipped {
            let clip = draw.clip.unwrap();
            assert!(
                windows_in_view().any(|window| contains(window, clip)),
                "clip {clip:?} is not a window ({t})"
            );
        }
        // The wall itself, and the frame, cross bars and sill of each window.
        assert_eq!(unclipped.len(), 1 + 3 * WINDOWS.len(), "at {t}");
        for draw in unclipped {
            assert!(
                contains(grown(WALL, 4.0), draw.bounds),
                "{draw:?} outside the wall"
            );
        }
        assert_eq!(canvas.saved_states(), 0, "save and restore are balanced");
        assert!(!canvas.unbalanced_restore);
    }
}

#[test]
fn stars_only_at_night() {
    for t in times_of_day() {
        let stars = draw_scenery(&scene_at(t))
            .draws
            .iter()
            .filter(|draw| is_star(draw))
            .count();
        if sky_at(t).stars > 0.0 {
            assert_eq!(stars, STAR_COUNT * WINDOWS.len(), "all stars at {t}");
        } else {
            assert_eq!(stars, 0, "no stars by day ({t})");
        }
    }
    assert_eq!(sky_at(0.5).stars, 0.0);
    assert!(sky_at(0.95).stars > 0.0);
}

#[test]
fn torches_light_the_room_only_with_their_glow() {
    for t in [0.5, 0.95] {
        let mut canvas = MockCanvas::new();
        draw_room_lighting(&mut canvas, &scene_at(t));
        let lighter: Vec<_> = canvas
            .draws
            .iter()
            .filter(|draw| draw.composite == Composite::Lighter)
            .collect();
        assert_eq!(lighter.len(), 2, "one glow per torch");
        assert!(
            lighter
                .iter()
                .all(|draw| matches!(draw.paint, Paint::Gradient(_)))
        );
        let last = canvas.draws.last().unwrap();
        assert_eq!(
            last.composite,
            Composite::SourceOver,
            "flames drawn normally"
        );
        assert_eq!(canvas.saved_states(), 0);
        assert!(canvas.draws.iter().all(|draw| draw.alpha == 1.0));
    }
}

#[test]
fn clouds_fade_at_night() {
    let cloud_alpha = |t| {
        let canvas = draw_scenery(&scene_at(t));
        let clouds = canvas.draws.iter().filter(|draw| draw.alpha < 1.0);
        clouds.map(|draw| draw.alpha).fold(f64::NAN, f64::max)
    };
    assert!((cloud_alpha(0.5) - 0.8).abs() < 1e-9);
    assert!(cloud_alpha(0.95) < 0.5);
}

#[test]
fn the_room_darkens_only_without_full_daylight() {
    let darkened = |t| {
        let mut canvas = MockCanvas::new();
        draw_room_lighting(&mut canvas, &scene_at(t));
        let first = canvas.draws.first().unwrap();
        first.kind == DrawKind::FillRect && first.composite == Composite::SourceOver
    };
    assert!(!darkened(0.5));
    assert!(darkened(0.95));
}

#[test]
fn the_paint_layer_covers_the_wall_below_the_windows() {
    let paint_layer = RgbaImage::new(WALL.width as u32, WALL.height as u32);
    let mut canvas = MockCanvas::new();
    draw_wall(&mut canvas, &scene_at(0.5), Some(&paint_layer));
    let image = canvas
        .draws
        .iter()
        .position(|draw| draw.kind == DrawKind::Image)
        .expect("the paint layer is drawn");
    assert_eq!(canvas.draws[image].bounds, WALL);
    assert!(
        canvas.draws[..image].iter().all(|draw| draw.clip.is_none()),
        "before the windows"
    );
}
