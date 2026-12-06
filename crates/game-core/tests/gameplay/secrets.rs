//! The secrets of a deep press (#74): the delighted cat and Ra's help.

use game_core::day::sun_position;
use game_core::{CAT_DELIGHT_DURATION, CatState, Event, Outcome, SLEEPING_CAT_AREA};

use super::Play;

/// The centre of the sleeping cat.
fn cat_centre() -> (f64, f64) {
    (
        SLEEPING_CAT_AREA.x + SLEEPING_CAT_AREA.width / 2.0,
        SLEEPING_CAT_AREA.y + SLEEPING_CAT_AREA.height / 2.0,
    )
}

/// Sets the time to the morning, with the sun seen through the left window; returns where it is.
fn sun_in_the_window(play: &mut Play) -> (f64, f64) {
    let day_length = play.game.config().day_length;
    play.game.set_elapsed(0.1 * day_length);
    let sun = play
        .game
        .visible_sun()
        .expect("the sun shows in the morning");
    (sun.x, sun.y)
}

mod the_cat {
    use super::*;

    #[test]
    fn stretches_happily_after_a_deep_press() {
        let mut play = Play::new();
        play.game.cat_mut().sleep_timer = 100.0;
        assert_eq!(play.game.cat_delight(), None);
        let (x, y) = cat_centre();
        assert_eq!(play.game.deep_press(x, y), Some(Event::CatDelighted));
        play.step_seconds(CAT_DELIGHT_DURATION / 2.0);
        let progress = play.game.cat_delight().unwrap();
        assert!((progress - 0.5).abs() < 0.01);
        assert_eq!(play.game.deep_press(x, y), None, "already delighted");
        play.step_seconds(CAT_DELIGHT_DURATION);
        assert_eq!(play.game.cat_delight(), None);
        assert_eq!(
            play.game.deep_press(x, y),
            Some(Event::CatDelighted),
            "again"
        );
    }

    #[test]
    fn does_not_wake_up_earlier() {
        let mut play = Play::new();
        play.game.cat_mut().sleep_timer = 2.0;
        let (x, y) = cat_centre();
        play.game.deep_press(x, y);
        play.step_seconds(1.9);
        assert_eq!(play.game.cat().state, CatState::Sleeping);
        assert!((play.game.cat().sleep_timer - 0.1).abs() < 1e-6);
        play.step_seconds(0.2);
        assert_eq!(play.game.cat().state, CatState::Walking);
        assert_eq!(play.game.cat_delight(), None, "awake, it stops stretching");
    }

    #[test]
    fn only_when_asleep_and_pressed_upon() {
        let mut play = Play::new();
        let (x, y) = cat_centre();
        assert_eq!(play.game.deep_press(x - 100.0, y), None, "beside the cat");
        play.game.cat_mut().state = CatState::Walking;
        assert_eq!(play.game.deep_press(x, y), None, "awake");
    }
}

mod the_sun {
    use super::*;

    #[test]
    fn stands_still_for_15_seconds() {
        let mut play = Play::with_cat_asleep();
        let (x, y) = sun_in_the_window(&mut play);
        let elapsed = play.game.elapsed();
        assert_eq!(
            play.game.deep_press(x + 5.0, y - 5.0),
            Some(Event::RaHaltedTheSun)
        );
        play.step_seconds(14.9);
        assert_eq!(play.game.elapsed(), elapsed, "time stands still");
        assert!(play.game.sun_halt_left() > 0.0);
        play.input.right = true;
        play.step_seconds(1.1);
        assert!(play.game.player().x > 150.0, "Anubis works on meanwhile");
        assert_eq!(play.game.sun_halt_left(), 0.0);
        assert!(
            play.game.elapsed() > elapsed + 0.9,
            "and then the day goes on"
        );
    }

    #[test]
    fn only_once_per_game() {
        let mut play = Play::with_cat_asleep();
        let (x, y) = sun_in_the_window(&mut play);
        assert!(play.game.deep_press(x, y).is_some());
        play.step_seconds(16.0);
        assert_eq!(play.game.deep_press(x, y), None);
        play.game.reset();
        assert!(!play.game.had_ras_help());
        let (x, y) = sun_in_the_window(&mut play);
        assert_eq!(play.game.deep_press(x, y), Some(Event::RaHaltedTheSun));
    }

    #[test]
    fn only_while_seen_through_a_window() {
        let mut play = Play::new();
        let day_length = play.game.config().day_length;
        // High in the sky between the windows: behind the wall.
        play.game.set_elapsed(0.425 * day_length);
        assert_eq!(play.game.visible_sun(), None);
        let sun = sun_position(play.game.day_progress()).unwrap();
        assert_eq!(play.game.deep_press(sun.x, sun.y), None);
        // Before sunrise.
        play.game.set_elapsed(0.0);
        assert_eq!(play.game.visible_sun(), None);
        let (x, y) = sun_in_the_window(&mut play);
        assert_eq!(play.game.deep_press(x + 40.0, y), None, "beside the sun");
    }

    #[test]
    fn credits_ra_on_the_end_screen() {
        let mut play = Play::new();
        let (x, y) = sun_in_the_window(&mut play);
        play.game.deep_press(x, y);
        assert!(play.game.had_ras_help());
        let config = play.game.config_mut();
        config.brush_radius = 1000.0;
        config.paint_coat_rate = 1000.0;
        play.input.action = true;
        play.step(10);
        assert_eq!(play.game.outcome(), Some(Outcome::Won));
        let screen = play.game.end_screen().unwrap();
        assert!(
            screen.lines[0].ends_with("with Ra's help."),
            "{:?}",
            screen.lines
        );
    }

    #[test]
    fn waits_during_a_pause() {
        let mut play = Play::with_cat_asleep();
        let (x, y) = sun_in_the_window(&mut play);
        play.game.deep_press(x, y);
        play.game.pause();
        play.step_seconds(20.0);
        assert_eq!(
            play.game.sun_halt_left(),
            play.game.config().sun_halt_duration
        );
    }
}

#[test]
fn nothing_happens_while_paused_or_after_the_end() {
    let mut play = Play::new();
    let (x, y) = cat_centre();
    play.game.pause();
    assert_eq!(play.game.deep_press(x, y), None);
    play.game.resume();
    play.game.set_elapsed(play.game.config().day_length);
    play.step(1);
    assert_eq!(play.game.deep_press(x, y), None);
}
