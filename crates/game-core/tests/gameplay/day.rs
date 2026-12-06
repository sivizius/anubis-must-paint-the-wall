//! The day and how the game ends, as in `test/day.test.mjs`.

use game_core::day::{SUN_RISE, sun_position};
use game_core::layout::WALL;
use game_core::{Event, Outcome};

use super::Play;

#[test]
fn starts_before_sunrise() {
    let mut play = Play::new();
    play.step(1);
    assert!(play.game.day_progress() < SUN_RISE);
    assert_eq!(sun_position(play.game.day_progress()), None);
    assert_eq!(play.game.end_screen(), None);
}

#[test]
fn ends_the_game_when_the_night_is_complete() {
    let mut play = Play::with_cat_asleep();
    play.game.set_elapsed(play.game.config().day_length - 0.5);
    play.step_seconds(0.4);
    assert!(!play.game.is_over());
    play.step_seconds(0.2);
    assert_eq!(play.game.outcome(), Some(Outcome::Night));
    assert_eq!(play.game.day_progress(), 1.0);
    assert_eq!(play.take_events(), [Event::GameOver(Outcome::Night)]);
    let screen = play.game.end_screen().unwrap();
    assert_eq!(screen.title, "NIGHT HAS FALLEN");
    assert_eq!(screen.lines[1], "and only 0% of the wall is painted.");
}

#[test]
fn is_won_by_painting_the_whole_wall() {
    let mut play = Play::new();
    // A brush as large as the wall and coats as thick as they get finish it in a few strokes.
    let config = play.game.config_mut();
    config.brush_radius = 1000.0;
    config.paint_coat_rate = 1000.0;
    play.input.action = true;
    play.step(10);
    assert_eq!(play.game.outcome(), Some(Outcome::Won));
    assert!(play.game.painted_percent() >= 100);
    assert_eq!(play.take_events(), [Event::GameOver(Outcome::Won)]);
    let screen = play.game.end_screen().unwrap();
    assert_eq!(screen.title, "WALL PAINTED!");
    assert_eq!(screen.lines[0], "Anubis finished at dawn, after 00:00.1.");

    let elapsed = play.game.elapsed();
    play.step(10);
    assert_eq!(play.game.elapsed(), elapsed, "the clock stops");
}

#[test]
fn still_ends_when_the_cat_knocks_over_the_bucket() {
    let mut play = Play::new();
    play.game.player_mut().x = WALL.x + 15.0;
    play.game.cat_mut().sleep_timer = 0.0;
    play.step_seconds(6.0);
    assert_eq!(play.game.outcome(), Some(Outcome::Bucket));
    assert_eq!(play.game.end_screen().unwrap().title, "GAME OVER");
}

#[test]
fn starts_a_new_day_on_restart() {
    let mut play = Play::with_cat_asleep();
    play.game.set_elapsed(play.game.config().day_length);
    play.step(1);
    assert!(play.game.is_over());
    play.game.reset();
    play.step(1);
    assert!(!play.game.is_over());
    assert!(play.game.day_progress() < 0.01);
}
