//! Pausing the game (#36).

use game_core::{CatState, Outcome};

use super::Play;

#[test]
fn nothing_moves_while_paused() {
    let mut play = Play::new();
    play.game.cat_mut().sleep_timer = 0.5;
    play.step(1);
    play.game.pause();
    assert!(play.game.is_paused());
    let before = play.game.clone();
    play.input.right = true;
    play.input.action = true;
    play.step_seconds(5.0);
    assert_eq!(play.game.elapsed(), before.elapsed(), "no time passes");
    assert_eq!(
        play.game.scene_time(),
        before.scene_time(),
        "the scene stands still"
    );
    assert_eq!(play.game.player(), before.player(), "no input acts");
    assert_eq!(play.game.cat(), before.cat(), "the cat sleeps on");
    assert_eq!(play.game.painted_percent(), 0);
    assert!(play.take_events().is_empty());
}

#[test]
fn goes_on_where_it_stopped_when_resumed() {
    let mut play = Play::with_cat_asleep();
    play.step_seconds(1.0);
    play.game.toggle_pause();
    play.step_seconds(3.0);
    play.game.toggle_pause();
    assert!(!play.game.is_paused());
    play.input.right = true;
    play.step_seconds(1.0);
    assert!((play.game.elapsed() - 2.0).abs() < 1e-6);
    assert!(play.game.player().x > 150.0, "Anubis walks again");
}

#[test]
fn the_cat_does_not_wake_up_during_a_pause() {
    let mut play = Play::new();
    play.game.cat_mut().sleep_timer = 0.1;
    play.game.pause();
    play.step_seconds(2.0);
    assert_eq!(play.game.cat().state, CatState::Sleeping);
    play.game.resume();
    play.step_seconds(0.2);
    assert_eq!(play.game.cat().state, CatState::Walking);
}

#[test]
fn only_a_running_game_pauses() {
    let mut play = Play::with_cat_asleep();
    play.game.set_elapsed(play.game.config().day_length);
    play.step(1);
    assert_eq!(play.game.outcome(), Some(Outcome::Night));
    play.game.toggle_pause();
    assert!(!play.game.is_paused(), "the end screen is shown instead");
}

#[test]
fn a_new_day_is_not_paused() {
    let mut play = Play::new();
    play.game.pause();
    play.game.reset();
    assert!(!play.game.is_paused());
}
