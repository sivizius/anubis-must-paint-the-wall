//! Paints and their stripes on the real paint layer, as in `test/paint.test.mjs`.

use game_core::paint::TRANS_FLAG_STRIPES;
use game_core::{Game, MAX_PAINT, PaintId, PaintSelection, Rgb};

use super::Play;

const BLUE: Rgb = TRANS_FLAG_STRIPES[0];
const PINK: Rgb = TRANS_FLAG_STRIPES[1];
const WHITE: Rgb = TRANS_FLAG_STRIPES[2];

/// Centre of the n-th paint swatch in the HUD.
fn swatch_centre(n: usize) -> (f64, f64) {
    (584.0 + n as f64 * 23.0 + 9.0, 20.0)
}

/// The colour of a wall-local pixel, if it is painted.
fn colour_at(game: &Game, x: usize, y: usize) -> Option<Rgb> {
    let [r, g, b, a] = game.paint_layer().pixel(x, y);
    (a > 0).then(|| Rgb::new(r, g, b))
}

/// Selects a paint by clicking its swatch, like the browser does.
fn click_swatch(game: &mut Game, n: usize) {
    let (x, y) = swatch_centre(n);
    let id = game.paint_swatch_at(x, y).expect("a swatch");
    game.select_paint(id);
}

#[test]
fn the_trans_pride_flag_is_the_default() {
    assert_eq!(Play::new().game.paint_selection().id, PaintId::TransFlag);
}

#[test]
fn paints_each_stripe_in_its_own_colour() {
    let mut play = Play::new();
    // On the ground the stroke reaches from the lower pink stripe down to the floor.
    play.paint_one_frame();
    let brush_x = play.game.brush_position().x as usize;
    let game = &play.game;
    assert_eq!(
        colour_at(game, brush_x, 275),
        Some(PINK),
        "lower pink stripe"
    );
    assert_eq!(
        colour_at(game, brush_x, 300),
        Some(BLUE),
        "bottom blue stripe"
    );
    assert_eq!(
        colour_at(game, brush_x, 349),
        Some(BLUE),
        "down to the floor"
    );
    assert_eq!(
        colour_at(game, brush_x, 260),
        None,
        "nothing above the stroke"
    );
    assert_eq!(
        colour_at(game, brush_x, 175),
        None,
        "nothing on the white stripe"
    );
}

#[test]
fn switches_the_brush_colour_by_itself_while_climbing() {
    let mut play = Play::with_cat_asleep();
    play.go_to_ladder();
    play.input.up = true;
    play.step_seconds(5.0);
    play.input.up = false;
    assert_eq!(play.game.brush_colour(), Some(BLUE), "top stripe");
    play.paint_one_frame();
    let brush_x = play.game.brush_position().x as usize;
    assert_eq!(colour_at(&play.game, brush_x, 10), Some(BLUE));

    play.game.player_mut().climb_height = 127.0; // brush at the middle of the wall
    assert_eq!(play.game.brush_colour(), Some(WHITE));
    play.paint_one_frame();
    let brush = play.game.brush_position();
    assert_eq!(
        colour_at(&play.game, brush.x as usize, brush.y as usize),
        Some(WHITE)
    );
}

#[test]
fn selects_a_colour_by_its_swatch() {
    let mut play = Play::new();
    click_swatch(&mut play.game, 2);
    assert_eq!(play.game.paint_selection().id, PaintId::Red);
    play.paint_one_frame();
    let brush = play.game.brush_position();
    assert_eq!(
        colour_at(&play.game, brush.x as usize, brush.y as usize),
        Some(Rgb::hex("#dc2626"))
    );
}

#[test]
fn cycles_through_the_paints() {
    let mut game = Game::new(1);
    game.cycle_paint(1);
    assert_eq!(game.paint_selection().id, PaintId::Blue);
    game.cycle_paint(-1);
    game.cycle_paint(-1);
    assert_eq!(game.paint_selection().id, PaintId::Custom, "wraps around");
}

#[test]
fn uses_a_custom_colour() {
    let mut play = Play::new();
    play.game.set_custom_colour(Rgb::hex("#123456"));
    assert_eq!(play.game.paint_selection().id, PaintId::Custom);
    play.paint_one_frame();
    let brush = play.game.brush_position();
    assert_eq!(
        colour_at(&play.game, brush.x as usize, brush.y as usize),
        Some(Rgb::hex("#123456"))
    );
}

#[test]
fn uses_up_paint_over_a_different_colour_but_not_over_the_same_one() {
    let mut play = Play::new();
    play.input.action = true;
    play.step_seconds(2.0); // until the paint is as opaque as it gets
    play.game.player_mut().paint = MAX_PAINT;
    play.paint_one_frame();
    assert_eq!(
        play.game.player().paint,
        MAX_PAINT,
        "same paint again is free"
    );

    click_swatch(&mut play.game, 5); // green
    play.paint_one_frame();
    assert!(
        play.game.player().paint < MAX_PAINT,
        "repainting in green costs paint"
    );
}

#[test]
fn keeps_the_selected_paint_when_restarting() {
    let mut game = Game::new(1);
    click_swatch(&mut game, 6);
    game.reset();
    assert_eq!(game.paint_selection().id, PaintId::Purple);
}

#[test]
fn restores_the_selection_and_custom_colour_in_the_next_game() {
    let mut first = Game::new(1);
    first.set_custom_colour(Rgb::hex("#abcdef"));
    click_swatch(&mut first, 6);
    let saved = first.paint_selection().to_json();

    let mut second = Game::new(2);
    second.set_paint_selection(PaintSelection::from_json(&saved));
    assert_eq!(second.paint_selection().id, PaintId::Purple);
    assert_eq!(second.paint_selection().custom_colour, Rgb::hex("#abcdef"));
}

#[test]
fn reads_what_the_javascript_version_saved() {
    let saved = r##"{"id":"custom","customColor":"#ABCDEF"}"##;
    let selection = PaintSelection::from_json(saved);
    assert_eq!(selection.id, PaintId::Custom);
    assert_eq!(selection.custom_colour, Rgb::hex("#abcdef"));
    assert_eq!(
        PaintSelection::from_json("{not json"),
        PaintSelection::default()
    );
}
