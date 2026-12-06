//! The room: the wall with its windows, the floor, the cat's bed, and the
//! torches that light the room at night.

use game_core::Rgb;
use game_core::layout::{FLOOR_Y, GROUND_Y, Rect, TORCHES, VIEW_HEIGHT, VIEW_WIDTH, WALL, WINDOWS};

use crate::Scene;
use crate::canvas::{Canvas, Composite, Rgba};
use crate::image::RgbaImage;
use crate::outside::draw_outside_view;
use crate::palette::{BRIGHT_GOLD, DARK_GOLD, GOLD, SHADOW, WALL_COLOUR};
use crate::shapes::{
    draw_glow, fill_circle, fill_ellipse, round_alpha, stroke_ellipse, stroke_line,
};

/// The cat's bed on the floor, right of the middle.
pub const BED_X: f64 = WALL.x + WALL.width * 0.75;
pub const BED_WIDTH: f64 = 68.0;

const WOOD: Rgb = Rgb::hex("#78350f");
const SILL: Rgb = Rgb::hex("#92400e");
const FLOOR_HEIGHT: f64 = 45.0;

/// Where a window is, in view coordinates.
pub fn window_in_view(window: &Rect) -> Rect {
    Rect::new(
        WALL.x + window.x,
        WALL.y + window.y,
        window.width,
        window.height,
    )
}

/// The wall with the paint on it (a wall-sized image, if any) and the windows.
pub fn draw_wall(canvas: &mut dyn Canvas, scene: &Scene, paint_layer: Option<&RgbaImage>) {
    canvas.set_fill(&WALL_COLOUR.into());
    canvas.fill_rect(WALL.x, WALL.y, WALL.width, WALL.height);
    if let Some(paint_layer) = paint_layer {
        canvas.draw_image(paint_layer, WALL.x, WALL.y);
    }
    for window in &WINDOWS {
        draw_window(canvas, scene, window_in_view(window));
    }
}

/// A window (in view coordinates) with a view of the desert, its frame and its sill.
pub fn draw_window(canvas: &mut dyn Canvas, scene: &Scene, window: Rect) {
    canvas.save();
    canvas.begin_path();
    canvas.rect(window.x, window.y, window.width, window.height);
    canvas.clip();
    draw_outside_view(canvas, scene, window);
    canvas.restore();

    // Frame with cross bars, and the sill.
    let centre_x = window.x + window.width / 2.0;
    let centre_y = window.y + window.height / 2.0;
    canvas.set_stroke(&WOOD.into());
    canvas.set_line_width(3.5);
    canvas.stroke_rect(window.x, window.y, window.width, window.height);
    canvas.set_line_width(1.5);
    canvas.begin_path();
    canvas.move_to(centre_x, window.y);
    canvas.line_to(centre_x, window.bottom());
    canvas.move_to(window.x, centre_y);
    canvas.line_to(window.right(), centre_y);
    canvas.stroke();
    canvas.set_fill(&SILL.into());
    canvas.fill_rect(window.x - 4.0, window.bottom(), window.width + 8.0, 5.0);
}

pub fn draw_floor(canvas: &mut dyn Canvas) {
    canvas.set_fill(&Rgb::hex("#52525b").into());
    canvas.fill_rect(WALL.x, FLOOR_Y, WALL.width, FLOOR_HEIGHT);
    canvas.set_stroke(&Rgb::hex("#3f3f46").into());
    canvas.set_line_width(1.5);
    stroke_line(canvas, WALL.x, FLOOR_Y, WALL.right(), FLOOR_Y);
}

/// The cat's bed: a red cushion with gold trim and tassels.
pub fn draw_bed(canvas: &mut dyn Canvas) {
    let half_width = BED_WIDTH / 2.0;
    canvas.set_fill(&SHADOW.into());
    fill_ellipse(canvas, BED_X, GROUND_Y, half_width + 2.0, 5.0);
    canvas.set_fill(&Rgb::hex("#b91c1c").into()); // cushion
    fill_ellipse(canvas, BED_X, GROUND_Y - 7.0, half_width, 10.0);
    canvas.set_stroke(&GOLD.into());
    canvas.set_line_width(1.5);
    stroke_ellipse(canvas, BED_X, GROUND_Y - 7.0, half_width, 10.0);
    canvas.set_fill(&Rgb::hex("#7f1d1d").into()); // hollow
    fill_ellipse(canvas, BED_X, GROUND_Y - 8.0, half_width - 8.0, 6.0);
    canvas.set_fill(&GOLD.into()); // tassels
    fill_circle(canvas, BED_X - half_width - 2.0, GROUND_Y - 4.0, 2.5);
    fill_circle(canvas, BED_X + half_width + 2.0, GROUND_Y - 4.0, 2.5);
}

/// How bright a torch burns right now, around 0.85.
pub fn torch_flicker(scene: &Scene, torch_x: f64) -> f64 {
    let time = scene.scene_time;
    0.85 + 0.1 * (time * 13.0 + torch_x).sin() + 0.05 * (time * 7.3 + torch_x * 0.5).sin()
}

/// A torch in its wall bracket, with a flickering flame above `(x, y)`.
pub fn draw_torch(canvas: &mut dyn Canvas, scene: &Scene, x: f64, y: f64) {
    canvas.set_fill(&WOOD.into()); // wooden handle
    canvas.fill_rect(x - 2.5, y, 5.0, 30.0);
    canvas.set_fill(&DARK_GOLD.into()); // bracket and bowl
    canvas.fill_rect(x - 8.0, y + 18.0, 16.0, 4.0);
    canvas.begin_path();
    canvas.move_to(x - 9.0, y - 2.0);
    canvas.line_to(x + 9.0, y - 2.0);
    canvas.line_to(x + 5.0, y + 6.0);
    canvas.line_to(x - 5.0, y + 6.0);
    canvas.fill();

    let height = 16.0 * torch_flicker(scene, x);
    let lean = (scene.scene_time * 5.0 + x).sin() * 2.0;
    canvas.set_fill(&Rgb::hex("#f97316").into()); // outer flame
    canvas.begin_path();
    canvas.move_to(x - 7.0, y - 2.0);
    canvas.quadratic_curve_to(x - 6.0, y - height * 0.6, x + lean, y - height - 4.0);
    canvas.quadratic_curve_to(x + 6.0, y - height * 0.6, x + 7.0, y - 2.0);
    canvas.fill();
    canvas.set_fill(&BRIGHT_GOLD.into()); // inner flame
    canvas.begin_path();
    canvas.move_to(x - 3.5, y - 2.0);
    canvas.quadratic_curve_to(x - 3.0, y - height * 0.4, x + lean * 0.6, y - height * 0.7);
    canvas.quadratic_curve_to(x + 3.0, y - height * 0.4, x + 3.5, y - 2.0);
    canvas.fill();
}

const NIGHT_SHADE: Rgb = Rgb::hex("#080a1e");
const TORCH_LIGHT: Rgb = Rgb::hex("#fb923c");
const TORCH_LIGHT_RADIUS: f64 = 130.0;

/// The room gets darker with the day, and the torches light it up; drawn over everything in the room.
pub fn draw_room_lighting(canvas: &mut dyn Canvas, scene: &Scene) {
    let light = scene.sky().light;
    let darkness = (1.0 - light) * 0.5;
    if darkness > 0.0 {
        canvas.set_fill(&Rgba::new(NIGHT_SHADE, round_alpha(darkness)).into());
        canvas.fill_rect(0.0, WALL.y, VIEW_WIDTH, VIEW_HEIGHT - WALL.y);
    }
    canvas.save();
    canvas.set_composite(Composite::Lighter);
    for (x, y) in TORCHES {
        let strength = (0.02 + 0.26 * (1.0 - light)) * torch_flicker(scene, x);
        draw_glow(
            canvas,
            x,
            y - 8.0,
            TORCH_LIGHT_RADIUS,
            TORCH_LIGHT,
            round_alpha(strength),
        );
    }
    canvas.restore();
    for (x, y) in TORCHES {
        draw_torch(canvas, scene, x, y);
    }
}
