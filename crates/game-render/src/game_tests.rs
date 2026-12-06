//! Tests of whole frames of the game, drawn on a recording canvas.

use game_core::layout::{FLOOR_Y, PAINT_BAR, RETRY_BUTTON, SHARE_BUTTON, WALL};
use game_core::paint::TRANS_FLAG_STRIPES;
use game_core::world::{BUCKET_X, LADDER_FOOT_BELOW_WALL};
use game_core::{CatState, Facing, Game, Input, PaintId, PlayerState, Rgb};

use crate::canvas::{Paint, Rgba};
use crate::cat::HEART_COLOUR;
use crate::end_screen::{COPIED_LABEL, SHARE_LABEL, ShareButton};
use crate::mock::{Draw, DrawKind, MockCanvas};
use crate::palette::{BRIGHT_GOLD, DANGER, EMPTY_BRUSH, HIGHLIGHT};
use crate::pause_screen::{HOW_TO_CONTINUE, PAUSED_TITLE};
use crate::{GameRenderer, Overlay};

const STEP: f64 = 1.0 / 60.0;

fn draw_frame(game: &Game, overlay: &Overlay) -> MockCanvas {
    let mut canvas = MockCanvas::new();
    GameRenderer::new().draw(&mut canvas, game, overlay);
    assert_eq!(canvas.saved_states(), 0, "save and restore are balanced");
    assert!(!canvas.unbalanced_restore);
    canvas
}

fn draw_game(game: &Game) -> MockCanvas {
    draw_frame(game, &Overlay::default())
}

fn is_colour(draw: &Draw, colour: Rgb) -> bool {
    matches!(draw.paint, Paint::Colour(Rgba { rgb, .. }) if rgb == colour)
}

fn fills_in(canvas: &MockCanvas, colour: Rgb) -> Vec<&Draw> {
    canvas
        .draws
        .iter()
        .filter(|draw| draw.kind != DrawKind::Stroke && draw.kind != DrawKind::StrokeRect)
        .filter(|draw| is_colour(draw, colour))
        .collect()
}

/// A gradient with hard-edged bands of the trans pride flag.
fn is_flag(draw: &Draw) -> bool {
    match &draw.paint {
        Paint::Gradient(gradient) => {
            let colours: Vec<_> = gradient.stops.iter().map(|stop| stop.colour.rgb).collect();
            colours.len() == 2 * TRANS_FLAG_STRIPES.len()
                && colours
                    .chunks(2)
                    .zip(TRANS_FLAG_STRIPES)
                    .all(|(pair, stripe)| pair == [stripe, stripe])
        }
        Paint::Colour(_) => false,
    }
}

/// Game over, as the night fell.
fn game_over() -> Game {
    let mut game = Game::new(1);
    let day_length = game.config().day_length;
    game.set_elapsed(day_length);
    game.update(STEP, &Input::default());
    assert!(game.is_over());
    game
}

#[test]
fn every_pose_of_anubis_is_drawn() {
    let states = [
        PlayerState::Walking,
        PlayerState::MovingLadder,
        PlayerState::Climbing,
        PlayerState::CarryingCat,
        PlayerState::PettingCat,
    ];
    for state in states {
        for facing in [Facing::Left, Facing::Right] {
            for (facing_wall, action_held) in [(false, false), (true, false), (true, true)] {
                let mut game = Game::new(1);
                let ladder_centre = game.ladder().centre();
                let player = game.player_mut();
                player.state = state;
                player.facing = facing;
                player.facing_wall = facing_wall;
                player.walk_cycle = 1.0;
                if state == PlayerState::Climbing {
                    player.x = ladder_centre;
                    player.climb_height = 80.0;
                }
                let overlay = Overlay {
                    action_held,
                    ..Overlay::default()
                };
                let canvas = draw_frame(&game, &overlay);
                assert!(!canvas.draws.is_empty(), "{state:?}");
            }
        }
    }
}

#[test]
fn anubis_casts_a_shadow_only_on_the_floor() {
    let shadow = |game: &Game| {
        let x = game.player().x;
        draw_game(game).draws.iter().any(|draw| {
            matches!(draw.paint, Paint::Colour(Rgba { alpha, .. }) if alpha == 0.35)
                && (draw.bounds.x + draw.bounds.width / 2.0 - x).abs() < 1e-9
        })
    };
    let mut game = Game::new(1);
    assert!(shadow(&game));
    game.player_mut().state = PlayerState::Climbing;
    game.player_mut().climb_height = 50.0;
    assert!(!shadow(&game));
}

#[test]
fn petting_the_cat_shows_a_heart() {
    let mut game = Game::new(1);
    assert!(fills_in(&draw_game(&game), HEART_COLOUR).is_empty());
    game.player_mut().state = PlayerState::PettingCat;
    game.cat_mut().state = CatState::Carried;
    let canvas = draw_game(&game);
    let heart = fills_in(&canvas, HEART_COLOUR);
    assert_eq!(heart.len(), 3, "two circles and a triangle");
    assert!(
        heart
            .iter()
            .all(|draw| draw.alpha > 0.0 && draw.alpha <= 1.0)
    );
    let after = canvas
        .draws
        .iter()
        .skip_while(|draw| !is_colour(draw, HEART_COLOUR));
    assert!(
        after
            .filter(|draw| !is_colour(draw, HEART_COLOUR))
            .all(|draw| draw.alpha == 1.0),
        "the heart's opacity is reset"
    );
}

#[test]
fn the_brush_shows_the_paint_it_would_paint() {
    let mut game = Game::new(1);
    game.select_paint(PaintId::Red);
    let red = game.brush_colour().unwrap();
    assert!(!fills_in(&draw_game(&game), red).is_empty());
    game.player_mut().paint = 0.0;
    let canvas = draw_game(&game);
    let empty = fills_in(&canvas, EMPTY_BRUSH);
    assert!(
        empty
            .iter()
            .any(|draw| draw.kind == DrawKind::FillRect && draw.bounds.width == 9.0),
        "empty bristles"
    );
}

#[test]
fn the_hud_shows_the_painted_share_and_the_time() {
    let mut game = Game::new(1);
    let painting = Input {
        action: true,
        ..Input::default()
    };
    for _ in 0..60 {
        game.update(STEP, &painting);
    }
    assert!(game.painted_percent() > 0, "something is painted");
    let canvas = draw_game(&game);
    let texts = canvas.texts();
    let painted = format!("Wall Painted: {}%", game.painted_percent());
    assert!(texts.contains(&painted.as_str()), "{texts:?}");
    assert!(texts.contains(&"Time: 00:01.0"), "{texts:?}");
    assert!(texts.contains(&"Brush Paint:"));
}

#[test]
fn the_paint_bar_turns_red_when_low() {
    let bar = |paint: f64| {
        let mut game = Game::new(1);
        game.player_mut().paint = paint;
        let canvas = draw_game(&game);
        canvas
            .draws
            .iter()
            .find(|draw| {
                draw.kind == DrawKind::FillRect
                    && draw.bounds.x == PAINT_BAR.x + 2.0
                    && draw.bounds.y == PAINT_BAR.y + 2.0
            })
            .cloned()
            .expect("the paint bar")
    };
    let full = bar(100.0);
    assert!(is_flag(&full));
    assert_eq!(full.bounds.width, PAINT_BAR.width - 4.0);
    let low = bar(15.0);
    assert!(is_colour(&low, DANGER));
    assert!((low.bounds.width - (PAINT_BAR.width - 4.0) * 0.15).abs() < 1e-9);
}

#[test]
fn the_swatches_mark_the_selected_paint_and_the_custom_colour() {
    let mut game = Game::new(1);
    game.set_custom_colour(Rgb::hex("#123456"));
    let canvas = draw_game(&game);
    assert!(!fills_in(&canvas, Rgb::hex("#123456")).is_empty());
    assert_eq!(
        canvas.texts().iter().filter(|&&text| text == "+").count(),
        2,
        "outlined and filled"
    );
    let custom_swatch = game_core::layout::paint_swatch_rect(PaintId::Custom.index());
    let marker = canvas.draws.iter().find(|draw| {
        draw.kind == DrawKind::Fill
            && draw.bounds.y == custom_swatch.bottom() + 3.0
            && draw.bounds.height == 5.0
    });
    assert!(marker.is_some(), "a marker below the custom swatch");
}

#[test]
fn the_bucket_holds_the_current_paint() {
    let mut game = Game::new(1);
    let bucket_paint = |canvas: &MockCanvas| {
        canvas
            .draws
            .iter()
            .filter(|draw| {
                draw.kind == DrawKind::Fill
                    && (draw.bounds.x - (BUCKET_X - 14.0 + 2.5)).abs() < 1e-9
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let flag = bucket_paint(&draw_game(&game));
    assert_eq!(flag.len(), 1);
    assert!(is_flag(&flag[0]));
    game.select_paint(PaintId::Green);
    let green = bucket_paint(&draw_game(&game));
    assert_eq!(green.len(), 1);
    assert!(is_colour(&green[0], Rgb::hex("#16a34a")));
}

#[test]
fn the_ladder_is_lifted_while_carried() {
    let ladder_bottom = |game: &Game| {
        let ladder_x = game.ladder().x;
        draw_game(game)
            .draws
            .iter()
            .filter(|draw| draw.kind == DrawKind::Stroke && draw.bounds.x == ladder_x)
            .map(|draw| draw.bounds.bottom())
            .fold(f64::NAN, f64::max)
    };
    let mut game = Game::new(1);
    assert_eq!(ladder_bottom(&game), FLOOR_Y + LADDER_FOOT_BELOW_WALL);
    game.player_mut().state = PlayerState::MovingLadder;
    assert_eq!(
        ladder_bottom(&game),
        FLOOR_Y + LADDER_FOOT_BELOW_WALL - 10.0
    );
}

#[test]
fn the_sleeping_cat_snores_and_the_walking_cat_does_not() {
    let mut game = Game::new(1);
    assert!(draw_game(&game).texts().contains(&"Z"));
    game.cat_mut().state = CatState::Walking;
    game.cat_mut().x = WALL.x + 300.0;
    let canvas = draw_game(&game);
    assert!(!canvas.texts().contains(&"Z"));
    let shadow_x = WALL.x + 300.0 - 14.0;
    assert!(
        canvas
            .draws
            .iter()
            .any(|draw| (draw.bounds.x - shadow_x).abs() < 1e-9),
        "the walking cat's shadow"
    );
}

#[test]
fn the_pointer_circle_only_with_a_held_pointer() {
    let circle = |game: &Game, pointer| {
        let overlay = Overlay {
            pointer,
            ..Overlay::default()
        };
        draw_frame(game, &overlay).draws.iter().any(|draw| {
            draw.kind == DrawKind::Stroke
                && matches!(draw.paint, Paint::Colour(colour) if colour == Rgba::new(HIGHLIGHT, 0.5))
                && draw.circles == [(300.0, 200.0, 12.0)]
        })
    };
    let game = Game::new(1);
    assert!(!circle(&game, None));
    assert!(circle(&game, Some((300.0, 200.0))));
    assert!(
        !circle(&game_over(), Some((300.0, 200.0))),
        "not on the end screen"
    );
}

#[test]
fn the_end_screen_only_when_the_game_is_over() {
    let texts = |game: &Game| {
        draw_game(game)
            .texts()
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let playing = texts(&Game::new(1));
    assert!(!playing.iter().any(|text| text == "Try Again"));

    let game = game_over();
    let canvas = draw_game(&game);
    let end_screen = game.end_screen().unwrap();
    let texts = canvas.texts();
    let title = texts
        .iter()
        .position(|&text| text == end_screen.title)
        .expect("the title");
    assert_eq!(
        &texts[title + 1..],
        [
            end_screen.lines[0].as_str(),
            &end_screen.lines[1],
            "Try Again"
        ]
    );
    let button = canvas
        .draws
        .iter()
        .find(|draw| draw.kind == DrawKind::FillRect && draw.bounds == RETRY_BUTTON);
    assert!(button.is_some(), "the button");
}

#[test]
fn the_share_button_where_the_platform_can_share() {
    let game = game_over();
    let with_share = |share: ShareButton| {
        draw_frame(
            &game,
            &Overlay {
                share,
                ..Overlay::default()
            },
        )
    };
    let has_button = |canvas: &MockCanvas| {
        canvas
            .draws
            .iter()
            .any(|draw| draw.kind == DrawKind::FillRect && draw.bounds == SHARE_BUTTON)
    };
    let hidden = with_share(ShareButton::Hidden);
    assert!(!has_button(&hidden) && !hidden.texts().contains(&SHARE_LABEL));
    let share = with_share(ShareButton::Share);
    assert!(has_button(&share));
    assert_eq!(
        share.texts().last(),
        Some(&SHARE_LABEL),
        "below the retry button"
    );
    let copied = with_share(ShareButton::Copied);
    assert_eq!(copied.texts().last(), Some(&COPIED_LABEL));

    let playing = draw_frame(
        &Game::new(1),
        &Overlay {
            share: ShareButton::Share,
            ..Overlay::default()
        },
    );
    assert!(!has_button(&playing), "only on the end screen");
}

#[test]
fn the_shared_picture_shows_the_room_without_the_end_screen() {
    let game = game_over();
    let mut canvas = MockCanvas::new();
    GameRenderer::new().draw_picture(&mut canvas, &game);
    assert_eq!(canvas.saved_states(), 0);
    let end_screen = game.end_screen().unwrap();
    let texts = canvas.texts();
    assert!(!texts.contains(&end_screen.title) && !texts.contains(&"Try Again"));
    let wall = canvas
        .draws
        .iter()
        .any(|draw| draw.kind == DrawKind::FillRect && draw.bounds == WALL);
    assert!(wall, "the wall");
}

#[test]
fn the_paint_layer_is_uploaded_only_when_it_changed() {
    let mut game = Game::new(1);
    let painting = Input {
        action: true,
        ..Input::default()
    };
    game.update(STEP, &painting);
    let mut renderer = GameRenderer::new();
    let mut canvas = MockCanvas::new();
    renderer.draw(&mut canvas, &game, &Overlay::default());
    assert!(renderer.paint_layer.pixels().iter().all(|&byte| byte == 0));
    let changed = Overlay {
        paint_layer_changed: true,
        ..Overlay::default()
    };
    renderer.draw(&mut canvas, &game, &changed);
    assert_eq!(renderer.paint_layer.pixels(), game.paint_layer().rgba());
}

#[test]
fn the_pause_screen_only_while_paused() {
    let mut game = Game::new(1);
    let has_title = |game: &Game| draw_game(game).texts().contains(&PAUSED_TITLE);
    assert!(!has_title(&game));
    game.pause();
    let canvas = draw_game(&game);
    let texts = canvas.texts();
    let title = texts.iter().position(|&text| text == PAUSED_TITLE).unwrap();
    assert_eq!(&texts[title + 1..], HOW_TO_CONTINUE, "drawn last");
    game.resume();
    assert!(!has_title(&game));
}

#[test]
fn the_delighted_cat_stretches_with_a_heart_instead_of_snoring() {
    let mut game = Game::new(1);
    let snores = |canvas: &MockCanvas| canvas.texts().contains(&"Z");
    assert!(snores(&draw_game(&game)));
    let cat = game_core::SLEEPING_CAT_AREA;
    game.deep_press(cat.x + cat.width / 2.0, cat.y + cat.height / 2.0);
    game.update(0.5, &Input::default());
    let canvas = draw_game(&game);
    assert!(!snores(&canvas), "awake enough to stretch");
    let heart = fills_in(&canvas, HEART_COLOUR);
    assert_eq!(heart.len(), 3, "two circles and a triangle");
    assert!(heart.iter().all(|draw| draw.alpha > 0.0));
}

#[test]
fn the_halted_sun_glows() {
    let mut game = Game::new(1);
    let day_length = game.config().day_length;
    game.set_elapsed(0.1 * day_length);
    let sun = game.visible_sun().unwrap();
    let rays = |game: &Game| {
        draw_game(game)
            .draws
            .iter()
            .filter(|draw| draw.kind == DrawKind::Stroke && is_colour(draw, BRIGHT_GOLD))
            .filter(|draw| (draw.bounds.x - sun.x).abs() < 20.0)
            .filter(|draw| (draw.bounds.y - sun.y).abs() < 20.0)
            .count()
    };
    assert_eq!(rays(&game), 0);
    game.deep_press(sun.x, sun.y);
    let windows = game_core::layout::WINDOWS.len();
    assert_eq!(
        rays(&game),
        12 * windows,
        "rays around the sun, in each window's view"
    );
}
