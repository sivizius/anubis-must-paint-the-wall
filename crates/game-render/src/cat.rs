//! The cat: asleep in its bed (or stretching there, delighted), walking to the
//! bucket, carried by Anubis, or on his lap.

use core::f64::consts::{PI, TAU};

use game_core::Rgb;
use game_core::layout::GROUND_Y;
use game_core::world::Cat;

use crate::canvas::{Canvas, Font};
use crate::palette::{BLACK, BRIGHT_GOLD, FUR, GOLD, SHADOW, WHITE};
use crate::room::BED_X;
use crate::shapes::{fill_circle, fill_ellipse, fill_triangles};

/// The rising "z Z" above the sleeping cat starts again this often, in seconds.
const SNORE_PERIOD: f64 = 0.7;
/// A heart floats up from the cat on Anubis' lap this often, in seconds.
pub const HEART_PERIOD: f64 = 2.0;
pub const HEART_COLOUR: Rgb = Rgb::hex("#f472b6");
/// The heart above the delighted cat: how much larger than the petted cat's, and how far it rises.
const DELIGHT_HEART_SCALE: f64 = 1.8;
const DELIGHT_HEART_RISE: f64 = 22.0;

/// The cat curled up in its bed, with a rising "z Z"; `scene_time` moves the letters.
pub fn draw_sleeping_cat(canvas: &mut dyn Canvas, scene_time: f64) {
    let cx = BED_X - 3.0;
    let cy = GROUND_Y - 10.0;

    canvas.set_stroke(&FUR.into()); // tail curled around the body
    canvas.set_line_width(3.5);
    canvas.begin_path();
    canvas.arc(cx - 4.0, cy, 8.0, PI * 0.2, PI * 1.15, false);
    canvas.stroke();

    canvas.set_fill(&FUR.into());
    canvas.begin_path();
    canvas.ellipse(cx, cy, 11.0, 6.5, 0.0, 0.0, TAU, false); // body
    canvas.arc(cx + 9.0, cy - 2.0, 5.5, 0.0, TAU, false); // head
    canvas.fill();
    fill_triangles(
        canvas,
        &[
            [
                (cx + 5.0, cy - 6.0),
                (cx + 6.0, cy - 12.0),
                (cx + 10.0, cy - 7.0),
            ],
            [
                (cx + 10.0, cy - 7.0),
                (cx + 13.0, cy - 12.0),
                (cx + 14.0, cy - 6.0),
            ],
        ],
    );

    canvas.set_fill(&GOLD.into()); // collar
    canvas.fill_rect(cx + 4.0, cy - 1.0, 3.0, 4.5);
    canvas.set_stroke(&BRIGHT_GOLD.into()); // closed eye
    canvas.set_line_width(1.2);
    canvas.begin_path();
    canvas.arc(cx + 10.0, cy - 2.0, 2.0, 0.1 * PI, 0.9 * PI, false);
    canvas.stroke();

    draw_snoring(canvas, cx, cy, scene_time / SNORE_PERIOD);
}

/// The rising "z Z": white letters with a black outline.
fn draw_snoring(canvas: &mut dyn Canvas, cx: f64, cy: f64, t: f64) {
    let small_z_y = cy - 11.0 - (t % 1.0) * 8.0;
    let big_z_y = cy - 18.0 - ((t + 0.5) % 1.0) * 8.0;
    canvas.set_font(Font {
        size: 12,
        bold: true,
    });
    canvas.set_stroke(&BLACK.into());
    canvas.set_line_width(2.5);
    canvas.stroke_text("z", cx + 15.0, small_z_y);
    canvas.stroke_text("Z", cx + 22.0, big_z_y);
    canvas.set_fill(&WHITE.into());
    canvas.fill_text("z", cx + 15.0, small_z_y);
    canvas.fill_text("Z", cx + 22.0, big_z_y);
}

/// The cat on its way to the bucket, with its legs moving.
pub fn draw_walking_cat(canvas: &mut dyn Canvas, cat: &Cat) {
    let stride = cat.walk_cycle.sin() * 3.0;
    canvas.save();
    canvas.translate(cat.x, GROUND_Y);
    canvas.scale(cat.facing.sign(), 1.0);

    canvas.set_fill(&SHADOW.into());
    fill_ellipse(canvas, 0.0, 0.0, 14.0, 4.0);

    canvas.set_fill(&FUR.into()); // legs
    canvas.fill_rect(-9.0 + stride, -8.0, 3.0, 8.0);
    canvas.fill_rect(-4.0 - stride, -8.0, 3.0, 8.0);
    canvas.fill_rect(4.0 + stride, -8.0, 3.0, 8.0);
    canvas.fill_rect(8.0 - stride, -8.0, 3.0, 8.0);

    canvas.set_stroke(&FUR.into()); // tail
    canvas.set_line_width(3.0);
    canvas.begin_path();
    canvas.move_to(-10.0, -12.0);
    canvas.quadratic_curve_to(-17.0, -22.0, -13.0, -27.0);
    canvas.stroke();

    canvas.begin_path();
    canvas.ellipse(0.0, -11.0, 11.0, 5.5, 0.0, 0.0, TAU, false); // body
    canvas.arc(11.0, -15.0, 5.5, 0.0, TAU, false); // head
    canvas.fill();
    fill_triangles(
        canvas,
        &[
            [(8.0, -19.0), (9.0, -25.0), (12.0, -20.0)],
            [(12.0, -20.0), (14.0, -25.0), (16.0, -19.0)],
        ],
    );

    canvas.set_fill(&GOLD.into()); // collar
    canvas.fill_rect(6.0, -15.0, 3.0, 7.0);
    canvas.set_fill(&BRIGHT_GOLD.into()); // eye
    fill_circle(canvas, 13.0, -16.0, 1.5);

    canvas.restore();
}

/// The cat in Anubis' arm, in his coordinates (seen from the side, facing right).
pub fn draw_carried_cat(canvas: &mut dyn Canvas) {
    canvas.set_fill(&FUR.into());
    canvas.begin_path();
    canvas.ellipse(10.0, -40.0, 10.0, 5.5, 0.0, 0.0, TAU, false); // body
    canvas.arc(19.0, -43.0, 5.0, 0.0, TAU, false); // head
    canvas.fill();
    canvas.fill_rect(5.0, -36.0, 3.0, 6.0); // dangling legs
    canvas.fill_rect(12.0, -36.0, 3.0, 6.0);

    canvas.set_stroke(&FUR.into()); // tail
    canvas.set_line_width(2.5);
    canvas.begin_path();
    canvas.move_to(1.0, -40.0);
    canvas.quadratic_curve_to(-5.0, -34.0, -3.0, -29.0);
    canvas.stroke();

    fill_triangles(
        canvas,
        &[
            [(16.0, -47.0), (17.0, -52.0), (20.0, -48.0)],
            [(20.0, -48.0), (22.0, -52.0), (23.0, -47.0)],
        ],
    );
    canvas.set_fill(&GOLD.into()); // collar
    canvas.fill_rect(14.0, -43.0, 2.5, 6.0);
    canvas.set_fill(&BRIGHT_GOLD.into()); // eye
    fill_circle(canvas, 21.0, -44.0, 1.4);
}

/// The cat lying on Anubis' lap, eyes closed, while he strokes it; a heart now and then.
pub fn draw_cat_on_lap(canvas: &mut dyn Canvas, scene_time: f64) {
    canvas.set_fill(&FUR.into());
    canvas.begin_path();
    canvas.ellipse(8.0, -24.0, 12.0, 5.0, 0.0, 0.0, TAU, false); // body
    canvas.arc(20.0, -27.0, 5.0, 0.0, TAU, false); // head
    canvas.fill();
    fill_triangles(
        canvas,
        &[
            [(17.0, -31.0), (18.0, -36.0), (21.0, -32.0)],
            [(21.0, -32.0), (23.0, -36.0), (24.0, -31.0)],
        ],
    );
    canvas.set_stroke(&FUR.into()); // tail, swishing slowly
    canvas.set_line_width(2.5);
    canvas.begin_path();
    canvas.move_to(-3.0, -23.0);
    canvas.quadratic_curve_to(-12.0, -22.0 + (scene_time * 1.5).sin() * 3.0, -10.0, -15.0);
    canvas.stroke();
    canvas.set_fill(&GOLD.into()); // collar
    canvas.fill_rect(15.0, -28.0, 2.5, 6.0);
    canvas.set_stroke(&BRIGHT_GOLD.into()); // content, closed eye
    canvas.set_line_width(1.2);
    canvas.begin_path();
    canvas.arc(22.0, -28.0, 1.6, 0.1 * PI, 0.9 * PI, false);
    canvas.stroke();

    draw_floating_heart(canvas, scene_time);
}

/// A heart that floats up from the cat and fades, again every [`HEART_PERIOD`].
fn draw_floating_heart(canvas: &mut dyn Canvas, scene_time: f64) {
    let phase = (scene_time % HEART_PERIOD) / HEART_PERIOD;
    canvas.set_global_alpha(1.0 - phase);
    fill_heart(canvas, 22.0, -40.0 - phase * 18.0, 1.0);
    canvas.set_global_alpha(1.0);
}

/// A heart around `(x, y)`, `scale` times the size of the one above the petted cat.
fn fill_heart(canvas: &mut dyn Canvas, x: f64, y: f64, scale: f64) {
    canvas.set_fill(&HEART_COLOUR.into());
    fill_circle(canvas, x - 1.6 * scale, y, 1.9 * scale);
    fill_circle(canvas, x + 1.6 * scale, y, 1.9 * scale);
    fill_triangles(
        canvas,
        &[[
            (x - 3.4 * scale, y + 0.6 * scale),
            (x + 3.4 * scale, y + 0.6 * scale),
            (x, y + 4.5 * scale),
        ]],
    );
}

/// The delighted cat in its bed, `progress` (0 to 1) through its stretch: it
/// stretches out its front legs and raises its tail and rear, eyes happily
/// closed, then curls up again, while a heart pops up above it.
pub fn draw_delighted_cat(canvas: &mut dyn Canvas, progress: f64) {
    // Up to a full stretch half way, and back.
    let stretch = (PI * progress).sin();
    canvas.save();
    canvas.translate(BED_X - 3.0, GROUND_Y - 10.0);

    canvas.set_stroke(&FUR.into()); // tail, raised
    canvas.set_line_width(3.5);
    canvas.begin_path();
    canvas.move_to(-10.0, -1.0);
    canvas.quadratic_curve_to(-18.0, -4.0 - 6.0 * stretch, -15.0, -9.0 - 9.0 * stretch);
    canvas.stroke();

    canvas.set_fill(&FUR.into());
    let paw_reach = 8.0 + 14.0 * stretch; // front legs, stretched out beyond the head
    canvas.fill_rect(4.0, 3.0, paw_reach, 2.5);
    canvas.fill_rect(4.0, 5.5, paw_reach - 3.0, 2.5);
    canvas.begin_path(); // body, its rear raised
    canvas.ellipse(
        -1.0,
        -1.0 - 2.0 * stretch,
        11.0 + 3.0 * stretch,
        6.5 - stretch,
        0.25 * stretch,
        0.0,
        TAU,
        false,
    );
    canvas.fill();

    // The head, low between the front legs at full stretch.
    let head = (10.0 + 4.0 * stretch, -2.0 + 2.0 * stretch);
    draw_happy_head(canvas, head);
    canvas.restore();

    draw_popping_heart(canvas, progress);
}

/// The cat's head with its eyes closed happily (curved upwards), at `(x, y)` in its coordinates.
fn draw_happy_head(canvas: &mut dyn Canvas, (x, y): (f64, f64)) {
    fill_circle(canvas, x, y, 5.5);
    fill_triangles(
        canvas,
        &[
            [(x - 4.0, y - 4.0), (x - 3.0, y - 10.0), (x + 1.0, y - 5.0)],
            [(x + 1.0, y - 5.0), (x + 4.0, y - 10.0), (x + 5.0, y - 4.0)],
        ],
    );
    canvas.set_fill(&GOLD.into()); // collar
    canvas.fill_rect(x - 5.0, y + 1.0, 3.0, 4.5);
    canvas.set_stroke(&BRIGHT_GOLD.into());
    canvas.set_line_width(1.2);
    canvas.begin_path();
    canvas.arc(x + 1.5, y, 1.8, 1.1 * PI, 1.9 * PI, false);
    canvas.stroke();
}

/// The heart above the delighted cat: it pops up, grows, rises and fades away.
fn draw_popping_heart(canvas: &mut dyn Canvas, progress: f64) {
    let x = BED_X + 8.0;
    let y = GROUND_Y - 30.0 - progress * DELIGHT_HEART_RISE;
    let scale = DELIGHT_HEART_SCALE * (progress * 4.0).min(1.0);
    canvas.set_global_alpha(((1.0 - progress) * 2.0).min(1.0));
    fill_heart(canvas, x, y, scale);
    canvas.set_global_alpha(1.0);
}
