//! The ladder, and the paint bucket with the paint it spills.

use core::f64::consts::PI;

use game_core::Rgb;
use game_core::layout::{FLOOR_Y, GROUND_Y};
use game_core::paint::Paint as WallPaint;
use game_core::world::{BUCKET_X, Bucket, LADDER_FOOT_BELOW_WALL, LADDER_HEIGHT, Ladder};

use crate::canvas::{Canvas, Gradient};
use crate::shapes::{fill_ellipse, stroke_ellipse, stroke_line, wall_paint_style};

const LADDER_WOOD: Rgb = Rgb::hex("#d97706");
/// How far the ladder is lifted while Anubis carries it.
const LADDER_LIFT: f64 = 10.0;
/// Distance between the rungs, and of the lowest one above the foot.
const RUNG_SPACING: f64 = 24.0;
const LOWEST_RUNG: f64 = 22.0;

/// The ladder, lifted a bit while it is carried.
pub fn draw_ladder(canvas: &mut dyn Canvas, ladder: &Ladder, carried: bool) {
    let lift = if carried { LADDER_LIFT } else { 0.0 };
    let bottom = FLOOR_Y + LADDER_FOOT_BELOW_WALL - lift;
    let top = bottom - LADDER_HEIGHT;
    let right = ladder.right();

    canvas.set_stroke(&LADDER_WOOD.into());
    canvas.set_line_width(3.5);
    canvas.begin_path();
    canvas.move_to(ladder.x, bottom);
    canvas.line_to(ladder.x, top);
    canvas.move_to(right, bottom);
    canvas.line_to(right, top);
    canvas.stroke();

    canvas.set_line_width(2.0);
    let mut y = bottom - LOWEST_RUNG;
    while y > top {
        stroke_line(canvas, ladder.x, y, right, y);
        y -= RUNG_SPACING;
    }
}

/// How wide the puddle is when all paint is spilled.
const PUDDLE_WIDTH: f64 = 68.0;

/// The puddle of paint left of a knocked over bucket, growing with the spill.
pub fn draw_spilled_paint(canvas: &mut dyn Canvas, bucket: &Bucket, paint: WallPaint) {
    if bucket.spill <= 0.0 {
        return;
    }
    let width = PUDDLE_WIDTH * bucket.spill;
    let cx = BUCKET_X - 24.0 - width * 0.5;
    let radius_x = width * 0.55;
    canvas.set_fill(&wall_paint_style(
        paint,
        cx - radius_x,
        0.0,
        cx + radius_x,
        0.0,
    ));
    fill_ellipse(canvas, cx, GROUND_Y + 1.0, radius_x, 5.5 * bucket.spill);
}

const BUCKET_DARK_METAL: Rgb = Rgb::hex("#52525b");
const BUCKET_LIGHT_METAL: Rgb = Rgb::hex("#a1a1aa");
const BUCKET_OUTLINE: Rgb = Rgb::hex("#3f3f46");
const BUCKET_RIM: Rgb = Rgb::hex("#d4d4d8");
/// The paint surface disappears once this much is spilled.
const BUCKET_EMPTY_SPILL: f64 = 0.6;

/// The paint bucket, tilting over to the left while it is knocked over, with
/// the current paint inside.
pub fn draw_bucket(canvas: &mut dyn Canvas, bucket: &Bucket, paint: WallPaint) {
    canvas.save();
    // Pivot at the bottom left corner, so it tips over to the left.
    canvas.translate(BUCKET_X - 14.0, GROUND_Y);
    canvas.rotate(bucket.angle);

    let metal = Gradient::linear(0.0, 0.0, 28.0, 0.0)
        .stop(0.0, BUCKET_DARK_METAL)
        .stop(0.45, BUCKET_LIGHT_METAL)
        .stop(1.0, BUCKET_DARK_METAL);
    canvas.set_fill(&metal.into());
    canvas.begin_path();
    canvas.move_to(0.0, -22.0);
    canvas.line_to(2.0, -2.0);
    canvas.ellipse(14.0, -2.0, 12.0, 4.0, 0.0, PI, 0.0, true);
    canvas.line_to(28.0, -22.0);
    canvas.close_path();
    canvas.fill();
    canvas.set_stroke(&BUCKET_OUTLINE.into());
    canvas.set_line_width(1.4);
    canvas.stroke();

    canvas.set_fill(&BUCKET_OUTLINE.into()); // opening
    fill_ellipse(canvas, 14.0, -22.0, 14.0, 4.5);
    if !bucket.knocked_over || bucket.spill < BUCKET_EMPTY_SPILL {
        canvas.set_fill(&wall_paint_style(paint, 2.5, 0.0, 25.5, 0.0));
        fill_ellipse(canvas, 14.0, -21.5, 11.5, 3.3);
    }
    canvas.set_stroke(&BUCKET_RIM.into());
    canvas.set_line_width(1.5);
    stroke_ellipse(canvas, 14.0, -22.0, 14.0, 4.5);
    canvas.set_stroke(&BUCKET_LIGHT_METAL.into()); // handle
    canvas.begin_path();
    canvas.arc(14.0, -20.0, 14.0, PI * 0.08, PI * 0.92, false);
    canvas.stroke();

    canvas.restore();
}
