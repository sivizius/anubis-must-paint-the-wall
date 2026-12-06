//! Anubis: walking with his brush, carrying the ladder or the cat, climbing
//! (from the side, or from behind facing the wall), and petting the cat.

use core::f64::consts::PI;

use game_core::layout::GROUND_Y;
use game_core::world::{Facing, Player, PlayerState};
use game_core::{Game, Rgb};

use crate::canvas::{Canvas, Rgba};
use crate::cat::{draw_carried_cat, draw_cat_on_lap};
use crate::palette::{BACKGROUND, BLACK, BRIGHT_GOLD, DARK_GOLD, EMPTY_BRUSH, FUR, GOLD, LINEN};
use crate::shapes::{fill_circle, fill_ellipse, fill_triangles, stroke_line};

const PLAYER_SHADOW: Rgba = Rgba::new(BLACK, 0.35);
const BRUSH_HANDLE: Rgb = Rgb::hex("#451a03");
const BRUSH_FERRULE: Rgb = Rgb::hex("#71717a");
const ARM_WIDTH: f64 = 4.5;
const HAND_RADIUS: f64 = 3.2;

/// Anubis, with his shadow while he stands on the floor.
///
/// `action_held` tells whether the player holds the action, so that Anubis
/// reaches out with the brush while climbing.
pub fn draw_anubis(canvas: &mut dyn Canvas, game: &Game, action_held: bool) {
    let player = game.player();
    let base_y = GROUND_Y - player.climb_height;
    if player.climb_height == 0.0 {
        canvas.set_fill(&PLAYER_SHADOW.into());
        fill_ellipse(canvas, player.x, base_y, 16.0, 6.0);
    }
    match player.state {
        PlayerState::Climbing if player.facing_wall => {
            draw_from_behind(canvas, game, base_y, action_held);
        }
        PlayerState::PettingCat => draw_petting_cat(canvas, player, base_y, game.scene_time()),
        _ => draw_from_side(canvas, game, base_y),
    }
}

/// The colour on the bristles: whatever the brush would paint right now.
fn bristle_colour(game: &Game) -> Rgb {
    game.brush_colour().unwrap_or(EMPTY_BRUSH)
}

/// Anubis climbing, seen from behind, holding on to the ladder's rails.
fn draw_from_behind(canvas: &mut dyn Canvas, game: &Game, base_y: f64, action_held: bool) {
    let player = game.player();
    let ladder = game.ladder();
    let sway = (player.climb_height * 0.14).sin() * 3.0;
    let left_rail = ladder.x - player.x;
    let right_rail = ladder.right() - player.x;
    let painting = action_held && player.paint > 0.0;
    // The right hand holds the brush: on the rail, or reaching out to paint.
    let (brush_hand_x, brush_hand_y) = if painting {
        (player.facing.sign() * 18.0, -49.0)
    } else {
        (right_rail, -56.0 - sway)
    };

    canvas.save();
    canvas.translate(player.x, base_y);

    canvas.set_fill(&FUR.into()); // legs
    canvas.fill_rect(-9.0, -22.0 - sway, 6.0, 20.0);
    canvas.fill_rect(3.0, -22.0 + sway, 6.0, 20.0);
    canvas.set_fill(&LINEN.into()); // kilt
    canvas.fill_rect(-12.0, -34.0, 24.0, 15.0);
    canvas.set_fill(&GOLD.into()); // belt
    canvas.fill_rect(-12.0, -35.0, 24.0, 4.0);
    canvas.set_fill(&FUR.into()); // torso
    canvas.fill_rect(-12.0, -56.0, 24.0, 21.0);
    canvas.set_fill(&GOLD.into()); // collar
    canvas.begin_path();
    canvas.arc(0.0, -56.0, 12.0, 0.0, PI, false);
    canvas.fill();

    canvas.set_stroke(&FUR.into()); // arms
    canvas.set_line_width(ARM_WIDTH);
    canvas.begin_path();
    canvas.move_to(-11.0, -52.0);
    canvas.line_to(left_rail, -56.0 + sway);
    canvas.move_to(11.0, -52.0);
    canvas.line_to(brush_hand_x, brush_hand_y);
    canvas.stroke();
    canvas.set_fill(&FUR.into()); // hands
    fill_circle(canvas, left_rail, -56.0 + sway, HAND_RADIUS);
    if !painting {
        fill_circle(canvas, right_rail, -56.0 - sway, HAND_RADIUS);
    }

    canvas.save();
    canvas.translate(brush_hand_x, brush_hand_y);
    if painting && player.facing == Facing::Left {
        canvas.scale(-1.0, 1.0);
    }
    draw_brush_in_hand(canvas, bristle_colour(game));
    canvas.restore();

    draw_head_from_behind(canvas);
    canvas.restore();
}

/// The brush, held at its handle at the origin and pointing right.
fn draw_brush_in_hand(canvas: &mut dyn Canvas, bristles: Rgb) {
    canvas.set_stroke(&BACKGROUND.into());
    canvas.set_line_width(1.5);
    canvas.set_fill(&BRUSH_HANDLE.into());
    canvas.fill_rect(-2.0, -3.0, 11.0, 5.0);
    canvas.stroke_rect(-2.0, -3.0, 11.0, 5.0);
    canvas.set_fill(&BRUSH_FERRULE.into());
    canvas.fill_rect(9.0, -3.5, 4.0, 6.0);
    canvas.set_fill(&bristles.into());
    canvas.fill_rect(13.0, -5.0, 8.0, 9.0);
    canvas.stroke_rect(13.0, -5.0, 8.0, 9.0);
}

/// Ears, head and the stripes of the headdress, seen from behind.
fn draw_head_from_behind(canvas: &mut dyn Canvas) {
    canvas.set_fill(&FUR.into()); // ears
    fill_triangles(
        canvas,
        &[
            [(-8.0, -68.0), (-10.0, -92.0), (-2.0, -70.0)],
            [(8.0, -68.0), (10.0, -92.0), (2.0, -70.0)],
        ],
    );
    canvas.set_fill(&DARK_GOLD.into()); // inner ears
    fill_triangles(
        canvas,
        &[
            [(-6.0, -70.0), (-8.0, -86.0), (-4.0, -71.0)],
            [(6.0, -70.0), (8.0, -86.0), (4.0, -71.0)],
        ],
    );
    canvas.set_fill(&FUR.into()); // head
    fill_circle(canvas, 0.0, -64.0, 9.5);
    canvas.set_fill(&GOLD.into()); // headdress stripes
    canvas.fill_rect(-9.0, -63.0, 4.0, 13.0);
    canvas.fill_rect(5.0, -63.0, 4.0, 13.0);
}

/// The brush held in front of him, in side view.
fn draw_held_brush(canvas: &mut dyn Canvas, bristles: Rgb) {
    canvas.set_stroke(&BACKGROUND.into());
    canvas.set_line_width(1.5);
    canvas.set_fill(&BRUSH_HANDLE.into());
    canvas.fill_rect(8.0, -51.0, 12.0, 6.0);
    canvas.stroke_rect(8.0, -51.0, 12.0, 6.0);
    canvas.set_fill(&BRUSH_FERRULE.into());
    canvas.fill_rect(20.0, -52.0, 4.0, 8.0);
    canvas.set_fill(&bristles.into());
    canvas.fill_rect(24.0, -54.0, 9.0, 12.0);
    canvas.stroke_rect(24.0, -54.0, 9.0, 12.0);
}

/// Kilt, torso and head in side view, standing on hips at y = -22.
fn draw_upper_body_from_side(canvas: &mut dyn Canvas) {
    canvas.set_fill(&LINEN.into()); // kilt
    canvas.fill_rect(-11.0, -34.0, 22.0, 16.0);
    canvas.set_fill(&GOLD.into()); // belt
    canvas.fill_rect(-11.0, -35.0, 22.0, 4.0);
    canvas.set_fill(&FUR.into()); // torso
    canvas.fill_rect(-11.0, -56.0, 22.0, 21.0);
    canvas.set_fill(&GOLD.into()); // collar
    canvas.begin_path();
    canvas.arc(0.0, -55.0, 11.0, 0.0, PI, false);
    canvas.fill();

    canvas.set_fill(&FUR.into()); // ears
    fill_triangles(
        canvas,
        &[
            [(-7.0, -68.0), (-9.0, -92.0), (-1.0, -70.0)],
            [(0.0, -70.0), (3.0, -92.0), (7.0, -68.0)],
        ],
    );
    canvas.set_fill(&DARK_GOLD.into()); // inner ear
    fill_triangles(canvas, &[[(1.0, -71.0), (3.0, -86.0), (5.0, -70.0)]]);
    canvas.set_fill(&FUR.into());
    fill_circle(canvas, 0.0, -64.0, 9.0); // head
    canvas.fill_rect(3.0, -67.0, 13.0, 7.0); // snout
    canvas.set_fill(&GOLD.into()); // headdress stripe
    canvas.fill_rect(-9.0, -66.0, 5.0, 14.0);
    canvas.set_fill(&BRIGHT_GOLD.into()); // eye
    fill_circle(canvas, 3.0, -66.0, 2.0);
}

/// How far the legs swing while walking (radians), and how much he bobs.
const LEG_SWING: f64 = 0.45;
const WALK_BOB: f64 = 2.2;
/// While climbing in side view, the stretched leg reaches this far back or forward.
const CLIMB_REACH_BACK: f64 = -14.0;
const CLIMB_REACH_FORWARD: f64 = 2.0;

/// Anubis in side view; his local x axis points the way he faces.
fn draw_from_side(canvas: &mut dyn Canvas, game: &Game, base_y: f64) {
    let player = game.player();
    let climbing = player.state == PlayerState::Climbing;
    let walking = !climbing && player.walk_cycle > 0.0;
    let (leg_swing, bob) = if walking {
        let swing = player.walk_cycle.sin();
        (swing * LEG_SWING, swing.abs() * -WALK_BOB)
    } else {
        (0.0, 0.0)
    };

    canvas.save();
    canvas.translate(player.x, base_y);
    canvas.scale(player.facing.sign(), 1.0);

    canvas.set_fill(&FUR.into());
    if climbing {
        // One leg stretched out to the rung, nearest to the side of the ladder he faces.
        let ladder = game.ladder();
        let foot_x = match player.facing {
            Facing::Right => ladder.x + 8.0,
            Facing::Left => ladder.right() - 8.0,
        };
        let reach = ((foot_x - player.x) * player.facing.sign())
            .clamp(CLIMB_REACH_BACK, CLIMB_REACH_FORWARD);
        canvas.set_stroke(&FUR.into());
        canvas.set_line_width(6.0);
        stroke_line(canvas, -4.0, -22.0, reach, 0.0);
        canvas.fill_rect(2.0, -22.0, 6.0, 22.0);
    } else {
        for (hip_x, angle) in [(-5.0, -leg_swing), (5.0, leg_swing)] {
            canvas.save();
            canvas.translate(hip_x, -22.0 + bob);
            canvas.rotate(angle);
            canvas.fill_rect(-3.0, 0.0, 6.0, 22.0);
            canvas.restore();
        }
    }

    canvas.translate(0.0, bob);
    draw_upper_body_from_side(canvas);
    if player.state == PlayerState::CarryingCat {
        draw_carried_cat(canvas);
    } else {
        draw_held_brush(canvas, bristle_colour(game));
    }

    canvas.restore();
}

/// How much lower everything above the hips is while sitting.
const SITTING_DROP: f64 = 14.0;
/// Angles of the crossed shins.
const CROSSED_SHINS: [f64; 2] = [0.22, -0.22];

/// Anubis sitting cross-legged on the floor, stroking the cat on his lap.
fn draw_petting_cat(canvas: &mut dyn Canvas, player: &Player, base_y: f64, scene_time: f64) {
    canvas.save();
    canvas.translate(player.x, base_y);
    canvas.scale(player.facing.sign(), 1.0);

    canvas.set_fill(&FUR.into()); // crossed shins
    for angle in CROSSED_SHINS {
        canvas.save();
        canvas.translate(0.0, -5.0);
        canvas.rotate(angle);
        canvas.fill_rect(-15.0, -3.0, 30.0, 6.0);
        canvas.restore();
    }

    canvas.translate(0.0, SITTING_DROP);
    draw_upper_body_from_side(canvas);
    draw_cat_on_lap(canvas, scene_time);

    // The petting arm, stroking along the cat's back.
    let hand_x = 9.0 + (scene_time * 3.0).sin() * 7.0;
    canvas.set_stroke(&FUR.into());
    canvas.set_line_width(ARM_WIDTH);
    stroke_line(canvas, 4.0, -50.0, hand_x, -30.0);
    canvas.set_fill(&FUR.into());
    fill_circle(canvas, hand_x, -30.0, HAND_RADIUS);

    canvas.restore();
}
