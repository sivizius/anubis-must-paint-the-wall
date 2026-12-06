//! The view through the windows.
//!
//! Both windows look out onto one panorama (view coordinates): sky, sun or
//! moon, the desert with pyramids, the sphinx and the Nile. Anything outside a
//! window is hidden by the wall, so the view is drawn clipped to a window.

use core::f64::consts::{PI, TAU};

use game_core::Rgb;
use game_core::day::{Sky, SkyPosition, lit, moon_position, sun_position};
use game_core::layout::{
    HORIZON_Y, NILE_BOTTOM, NILE_TOP, PANORAMA_LEFT, PANORAMA_WIDTH, Rect, WALL, WINDOW_TOP_Y,
    wrap_across_panorama,
};

use crate::Scene;
use crate::canvas::{Canvas, Gradient, Rgba};
use crate::palette::{BRIGHT_GOLD, GOLD, WHITE};
use crate::shapes::{draw_glow, fill_circle, fill_triangles, round_alpha, stroke_line};

/// Repeatable "random" numbers from 0 to 1 for the scenery, the same as in the JavaScript version.
pub fn pseudo_random(n: f64) -> f64 {
    let v = (n * 127.1 + 311.7).sin() * 43758.5453;
    v - v.floor()
}

/// A star in the night sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    /// Phase of its twinkling, in radians.
    pub phase: f64,
}

pub const STAR_COUNT: usize = 48;

/// The n-th star, scattered over the sky of the panorama.
pub fn star(index: usize) -> Star {
    let n = index as f64;
    Star {
        x: PANORAMA_LEFT + pseudo_random(n) * PANORAMA_WIDTH,
        y: WINDOW_TOP_Y + pseudo_random(n + 100.0) * (HORIZON_Y - WINDOW_TOP_Y - 8.0),
        size: 0.7 + pseudo_random(n + 200.0) * 0.9,
        phase: pseudo_random(n + 300.0) * TAU,
    }
}

struct Cloud {
    offset: f64,
    y: f64,
    speed: f64,
    scale: f64,
}

const CLOUDS: [Cloud; 3] = [
    Cloud {
        offset: 0.0,
        y: WINDOW_TOP_Y + 14.0,
        speed: 7.0,
        scale: 1.0,
    },
    Cloud {
        offset: 150.0,
        y: WINDOW_TOP_Y + 30.0,
        speed: 4.5,
        scale: 0.7,
    },
    Cloud {
        offset: 290.0,
        y: WINDOW_TOP_Y + 8.0,
        speed: 5.5,
        scale: 0.85,
    },
];

struct Bird {
    offset: f64,
    y: f64,
    speed: f64,
    /// How fast it flaps its wings.
    flap: f64,
}

const BIRDS: [Bird; 3] = [
    Bird {
        offset: 40.0,
        y: WINDOW_TOP_Y + 24.0,
        speed: 38.0,
        flap: 9.0,
    },
    Bird {
        offset: 52.0,
        y: WINDOW_TOP_Y + 30.0,
        speed: 38.0,
        flap: 10.0,
    },
    Bird {
        offset: 250.0,
        y: WINDOW_TOP_Y + 40.0,
        speed: 30.0,
        flap: 8.0,
    },
];

/// Birds fly in daylight only.
const BIRDS_MIN_LIGHT: f64 = 0.6;

pub const SUN_RADIUS: f64 = 7.0;
const SUN_HIGH_COLOUR: Rgb = Rgb::hex("#fef08a");
const SUN_LOW_COLOUR: Rgb = Rgb::hex("#f97316");
pub const MOON_RADIUS: f64 = 6.0;
/// The halo of the sun that Ra holds: its size, its rays and how fast they turn (radians
/// per second), and how long it fades out at the end of the halt (seconds).
const HALTED_SUN_HALO_RADIUS: f64 = 34.0;
const HALTED_SUN_RAYS: u8 = 12;
const HALTED_SUN_RAY_SPEED: f64 = 0.4;
const HALTED_SUN_FADE: f64 = 1.0;

fn draw_sky_background(canvas: &mut dyn Canvas, area: Rect, sky: &Sky) {
    let gradient = Gradient::linear(0.0, area.y, 0.0, HORIZON_Y)
        .stop(0.0, sky.top)
        .stop(1.0, sky.bottom);
    canvas.set_fill(&gradient.into());
    canvas.fill_rect(area.x, area.y, area.width, HORIZON_Y - area.y + 1.0);
}

fn draw_stars(canvas: &mut dyn Canvas, scene: &Scene, visibility: f64) {
    if visibility <= 0.0 {
        return;
    }
    for star in (0..STAR_COUNT).map(star) {
        let twinkle = 0.6 + 0.4 * (scene.scene_time * 2.3 + star.phase).sin();
        canvas.set_fill(&Rgba::new(WHITE, round_alpha(visibility * twinkle)).into());
        canvas.fill_rect(star.x, star.y, star.size, star.size);
    }
}

/// How brightly the sun glows with `halt_left` seconds of Ra's halt left: fully, fading out at the end.
pub fn halted_sun_glow(halt_left: f64) -> f64 {
    (halt_left / HALTED_SUN_FADE).clamp(0.0, 1.0)
}

/// A golden halo with slowly turning rays around the sun that Ra holds.
fn draw_halted_sun_halo(canvas: &mut dyn Canvas, sun: SkyPosition, scene: &Scene) {
    let glow = scene.sun_glow;
    draw_glow(
        canvas,
        sun.x,
        sun.y,
        HALTED_SUN_HALO_RADIUS,
        BRIGHT_GOLD,
        0.75 * glow,
    );
    canvas.set_stroke(&Rgba::new(BRIGHT_GOLD, 0.8 * glow).into());
    canvas.set_line_width(1.5);
    let turn = scene.scene_time * HALTED_SUN_RAY_SPEED;
    for ray in 0..HALTED_SUN_RAYS {
        let angle = turn + TAU * f64::from(ray) / f64::from(HALTED_SUN_RAYS);
        let (sin, cos) = angle.sin_cos();
        let (inner, outer) = (SUN_RADIUS + 3.0, SUN_RADIUS + 10.0);
        stroke_line(
            canvas,
            sun.x + cos * inner,
            sun.y + sin * inner,
            sun.x + cos * outer,
            sun.y + sin * outer,
        );
    }
}

fn draw_sun(canvas: &mut dyn Canvas, sun: SkyPosition, scene: &Scene) {
    if scene.sun_glow > 0.0 {
        draw_halted_sun_halo(canvas, sun, scene);
    }
    // Low in the sky, the sun turns orange.
    let colour = SUN_HIGH_COLOUR.mix(SUN_LOW_COLOUR, (1.0 - sun.elevation).powf(1.5));
    draw_glow(canvas, sun.x, sun.y, 22.0, colour, 0.45);
    canvas.set_fill(&colour.into());
    fill_circle(canvas, sun.x, sun.y, SUN_RADIUS);
}

fn draw_moon(canvas: &mut dyn Canvas, moon: SkyPosition) {
    draw_glow(canvas, moon.x, moon.y, 18.0, Rgb::hex("#e0e7ff"), 0.3);
    canvas.set_fill(&Rgb::hex("#e5e7eb").into());
    fill_circle(canvas, moon.x, moon.y, MOON_RADIUS);
    canvas.set_fill(&Rgb::hex("#cbd5e1").into()); // craters
    fill_circle(canvas, moon.x - 2.0, moon.y - 1.5, 1.4);
    fill_circle(canvas, moon.x + 2.2, moon.y + 1.8, 1.0);
}

fn draw_clouds(canvas: &mut dyn Canvas, scene: &Scene, sky: &Sky) {
    canvas.set_fill(&lit(WHITE, sky.light).into());
    canvas.set_global_alpha(0.25 + 0.55 * sky.light);
    for cloud in &CLOUDS {
        let x = wrap_across_panorama(cloud.offset + scene.scene_time * cloud.speed);
        let k = cloud.scale;
        canvas.begin_path();
        canvas.ellipse(x, cloud.y, 13.0 * k, 4.5 * k, 0.0, 0.0, TAU, false);
        canvas.ellipse(
            x - 8.0 * k,
            cloud.y + 1.5 * k,
            8.0 * k,
            3.5 * k,
            0.0,
            0.0,
            TAU,
            false,
        );
        canvas.ellipse(
            x + 9.0 * k,
            cloud.y + k,
            9.0 * k,
            3.5 * k,
            0.0,
            0.0,
            TAU,
            false,
        );
        canvas.fill();
    }
    canvas.set_global_alpha(1.0);
}

fn draw_birds(canvas: &mut dyn Canvas, scene: &Scene, sky: &Sky) {
    if sky.light < BIRDS_MIN_LIGHT {
        return;
    }
    let time = scene.scene_time;
    canvas.set_stroke(&Rgb::hex("#1f2937").into());
    canvas.set_line_width(1.2);
    for bird in &BIRDS {
        let x = wrap_across_panorama(bird.offset + time * bird.speed);
        let y = bird.y + (time * 1.1 + bird.offset).sin() * 3.0;
        let wing = (time * bird.flap).sin() * 2.5;
        canvas.begin_path();
        canvas.move_to(x - 4.0, y - wing);
        canvas.line_to(x, y);
        canvas.line_to(x + 4.0, y - wing);
        canvas.stroke();
    }
}

/// A pyramid in the desert.
struct Pyramid {
    /// Centre of the base, relative to the wall's left edge.
    x: f64,
    /// Base, below the horizon.
    depth: f64,
    half_width: f64,
    height: f64,
    /// A gilded capstone, like the Great Pyramid once had.
    capstone: bool,
}

/// Giza in the left window, smaller pyramids in the right one.
const PYRAMIDS: [Pyramid; 5] = [
    Pyramid {
        x: 178.0,
        depth: 1.0,
        half_width: 25.0,
        height: 36.0,
        capstone: true,
    },
    Pyramid {
        x: 216.0,
        depth: 2.0,
        half_width: 29.0,
        height: 44.0,
        capstone: false,
    },
    Pyramid {
        x: 463.0,
        depth: 1.0,
        half_width: 19.0,
        height: 25.0,
        capstone: false,
    },
    Pyramid {
        x: 447.0,
        depth: 2.0,
        half_width: 6.0,
        height: 7.0,
        capstone: false,
    },
    Pyramid {
        x: 456.0,
        depth: 2.0,
        half_width: 6.0,
        height: 7.0,
        capstone: false,
    },
];

fn draw_pyramid(canvas: &mut dyn Canvas, pyramid: &Pyramid, light: f64) {
    let x = WALL.x + pyramid.x;
    let base_y = HORIZON_Y + pyramid.depth;
    let half_width = pyramid.half_width;
    let apex = (x, base_y - pyramid.height);
    canvas.set_fill(&lit(Rgb::hex("#d97706"), light).into()); // shaded side
    fill_triangles(
        canvas,
        &[[apex, (x - half_width, base_y), (x + 2.0, base_y)]],
    );
    canvas.set_fill(&lit(Rgb::hex("#f59e0b"), light).into()); // lit side
    fill_triangles(
        canvas,
        &[[apex, (x + 2.0, base_y), (x + half_width, base_y)]],
    );
    if pyramid.capstone {
        canvas.set_fill(&lit(Rgb::hex("#fef3c7"), light).into());
        let cap_y = base_y - pyramid.height * 0.72;
        let cap_half_width = half_width * 0.28;
        fill_triangles(
            canvas,
            &[[
                apex,
                (x - cap_half_width, cap_y),
                (x + cap_half_width, cap_y),
            ]],
        );
    }
}

fn draw_sphinx(canvas: &mut dyn Canvas, sx: f64, sy: f64, light: f64) {
    canvas.set_fill(&lit(Rgb::hex("#b45309"), light).into());
    canvas.fill_rect(sx - 16.0, sy - 8.0, 22.0, 8.0); // body
    canvas.fill_rect(sx + 4.0, sy - 3.0, 12.0, 3.0); // front paws
    fill_circle(canvas, sx - 15.0, sy - 4.0, 4.0); // haunch
    canvas.set_fill(&lit(Rgb::hex("#92400e"), light).into());
    fill_triangles(
        canvas,
        &[[
            (sx + 3.0, sy - 16.0),
            (sx - 1.0, sy - 7.0),
            (sx + 9.0, sy - 7.0),
        ]],
    ); // headdress
    canvas.set_fill(&lit(Rgb::hex("#d97706"), light).into());
    fill_circle(canvas, sx + 6.0, sy - 12.0, 3.5); // face
}

const PALM_FRONDS: usize = 6;

fn draw_palm(canvas: &mut dyn Canvas, scene: &Scene, x: f64, base_y: f64, height: f64, light: f64) {
    let time = scene.scene_time;
    let sway = (time * 1.3 + x).sin() * 1.5;
    let top_x = x + 3.0 + sway;
    let top_y = base_y - height;
    canvas.set_stroke(&lit(Rgb::hex("#78350f"), light).into()); // trunk
    canvas.set_line_width(2.5);
    canvas.begin_path();
    canvas.move_to(x, base_y);
    canvas.quadratic_curve_to(x - 2.0, base_y - height / 2.0, top_x, top_y);
    canvas.stroke();
    canvas.set_stroke(&lit(Rgb::hex("#15803d"), light).into()); // fronds
    canvas.set_line_width(2.0);
    for i in 0..PALM_FRONDS {
        let i = i as f64;
        let spread = i / (PALM_FRONDS - 1) as f64;
        let angle = PI + spread * PI + (time * 1.7 + i).sin() * 0.08;
        let tip_x = top_x + angle.cos() * 13.0;
        let tip_y = top_y + angle.sin() * 6.0 + 5.0;
        canvas.begin_path();
        canvas.move_to(top_x, top_y);
        canvas.quadratic_curve_to((top_x + tip_x) / 2.0, top_y - 4.0, tip_x, tip_y);
        canvas.stroke();
    }
}

const NILE_GLITTER_COUNT: usize = 12;

/// The Nile, with light glittering on the water and a felucca sailing by.
fn draw_nile(canvas: &mut dyn Canvas, scene: &Scene, area: Rect, sky: &Sky) {
    let time = scene.scene_time;
    canvas.set_fill(&lit(Rgb::hex("#0e7490"), sky.light).into());
    canvas.fill_rect(area.x, NILE_TOP, area.width, NILE_BOTTOM - NILE_TOP);
    canvas.set_fill(&Rgba::new(WHITE, round_alpha(0.15 + 0.35 * sky.light)).into());
    for i in 0..NILE_GLITTER_COUNT {
        let n = i as f64;
        let x = wrap_across_panorama(n * 37.0 + time * 6.0);
        let y = NILE_TOP + 1.0 + (i % 3) as f64 * 1.4;
        if (time * 3.0 + n).sin() > 0.0 {
            canvas.fill_rect(x, y, 4.0, 0.8);
        }
    }
    draw_felucca(canvas, scene, sky);
}

fn draw_felucca(canvas: &mut dyn Canvas, scene: &Scene, sky: &Sky) {
    let time = scene.scene_time;
    let x = wrap_across_panorama(260.0 + time * 9.0);
    let water_y = NILE_TOP + 2.0 + (time * 2.0).sin() * 0.6;
    canvas.set_fill(&lit(Rgb::hex("#78350f"), sky.light).into()); // hull
    canvas.begin_path();
    canvas.move_to(x - 10.0, water_y - 2.0);
    canvas.line_to(x + 10.0, water_y - 2.0);
    canvas.line_to(x + 6.0, water_y + 1.5);
    canvas.line_to(x - 7.0, water_y + 1.5);
    canvas.fill();
    canvas.set_fill(&lit(Rgb::hex("#fef3c7"), sky.light).into()); // lateen sail
    fill_triangles(
        canvas,
        &[[
            (x - 1.0, water_y - 3.0),
            (x + 9.0, water_y - 4.0),
            (x - 4.0, water_y - 19.0),
        ]],
    );
}

/// Draws the whole outside scene into `area` (a window, in view coordinates); clip to it first.
pub fn draw_outside_view(canvas: &mut dyn Canvas, scene: &Scene, area: Rect) {
    let t = scene.day_progress;
    let sky = scene.sky();
    draw_sky_background(canvas, area, &sky);
    draw_stars(canvas, scene, sky.stars);
    if let Some(sun) = sun_position(t) {
        draw_sun(canvas, sun, scene);
    }
    if let Some(moon) = moon_position(t) {
        draw_moon(canvas, moon);
    }
    draw_clouds(canvas, scene, &sky);
    draw_birds(canvas, scene, &sky);

    canvas.set_fill(&lit(GOLD, sky.light).into()); // sand
    canvas.fill_rect(area.x, HORIZON_Y, area.width, area.bottom() - HORIZON_Y);
    for pyramid in &PYRAMIDS {
        draw_pyramid(canvas, pyramid, sky.light);
    }
    draw_sphinx(canvas, WALL.x + 500.0, HORIZON_Y + 13.0, sky.light);
    draw_palm(
        canvas,
        scene,
        WALL.x + 236.0,
        HORIZON_Y + 15.0,
        26.0,
        sky.light,
    );
    draw_palm(
        canvas,
        scene,
        WALL.x + 520.0,
        HORIZON_Y + 15.0,
        22.0,
        sky.light,
    );
    draw_nile(canvas, scene, area, &sky);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pseudo_random_matches_the_javascript_version() {
        // pseudoRandom(0) and pseudoRandom(7) in game.js.
        assert!((pseudo_random(0.0) - 0.819311730145273).abs() < 1e-9);
        assert!((pseudo_random(7.0) - 0.9178549937641947).abs() < 1e-9);
        assert!((pseudo_random(347.0) - 0.8836317237728508).abs() < 1e-9);
    }

    #[test]
    fn stars_are_in_the_sky_of_the_panorama() {
        for star in (0..STAR_COUNT).map(star) {
            assert!(star.x >= PANORAMA_LEFT && star.x <= PANORAMA_LEFT + PANORAMA_WIDTH);
            assert!(star.y >= WINDOW_TOP_Y && star.y + star.size < HORIZON_Y);
        }
    }
}
