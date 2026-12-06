//! Sharing the result from the end screen.

use game_core::{Outcome, PaintId};

use super::Play;

#[test]
fn there_is_nothing_to_share_during_a_game() {
    let play = Play::new();
    assert_eq!(play.game.day_result(), None);
    assert!(!play.game.is_share_button_at(400.0, 350.0));
}

#[test]
fn a_painted_wall_is_shared_with_its_paint_and_time() {
    let mut play = Play::new();
    play.game.select_paint(PaintId::Purple);
    let config = play.game.config_mut();
    config.brush_radius = 1000.0;
    config.paint_coat_rate = 1000.0;
    play.input.action = true;
    play.step(10);
    let result = play.game.day_result().expect("the game is over");
    assert_eq!(result.outcome, Outcome::Won);
    assert_eq!(
        result.share_text(),
        "Anubis painted the wall purple at dawn, after 00:00! 🎨"
    );
    assert!(play.game.is_share_button_at(400.0, 350.0));
    assert!(!play.game.is_retry_button_at(400.0, 350.0));
}

#[test]
fn a_night_is_shared_with_how_much_was_painted() {
    let mut play = Play::with_cat_asleep();
    play.game.set_elapsed(play.game.config().day_length);
    play.step(1);
    let text = play.game.day_result().unwrap().share_text();
    assert!(text.starts_with("Night fell with 0% of Anubis' wall painted as a trans pride flag."));
}
