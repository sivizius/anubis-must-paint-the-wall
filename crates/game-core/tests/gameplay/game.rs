//! The basics, as in `test/game.test.mjs`.

use game_core::layout::WALL;
use game_core::world::{BUCKET_X, LADDER_HEIGHT, LADDER_WIDTH};
use game_core::{CatState, Event, Facing, Game, Input, MAX_PAINT, Outcome, PlayerState};

use super::{Play, nearly_equal};

#[test]
fn starts_with_a_fresh_state() {
    let mut play = Play::new();
    play.step(1);
    let game = &play.game;
    assert_eq!(game.player().x, 150.0);
    assert_eq!(game.player().state, PlayerState::Walking);
    assert_eq!(game.player().paint, MAX_PAINT);
    assert_eq!(game.cat().state, CatState::Sleeping);
    assert!(!game.is_over());
    assert_eq!(game.painted_percent(), 0);
    assert!(play.events.is_empty());
}

#[test]
fn the_seed_decides_how_long_the_cat_sleeps() {
    let sleep_timer = |seed| Game::new(seed).cat().sleep_timer;
    assert_eq!(sleep_timer(7), sleep_timer(7));
    assert_ne!(sleep_timer(7), sleep_timer(8));
    for seed in 0..100 {
        assert!((6.0..12.0).contains(&sleep_timer(seed)));
    }
}

#[test]
fn walks_and_stays_inside_the_wall() {
    let mut play = Play::with_cat_asleep();
    play.input.right = true;
    play.step_seconds(0.5);
    assert!(play.game.player().x > 150.0);
    assert_eq!(play.game.player().facing, Facing::Right);
    assert!(play.game.player().walk_cycle > 0.0);
    play.step_seconds(5.0);
    assert_eq!(play.game.player().x, WALL.right() - 15.0);
    assert_eq!(
        play.game.player().walk_cycle,
        0.0,
        "stands still at the end"
    );

    play.input.right = false;
    play.input.left = true;
    play.step_seconds(6.0);
    assert_eq!(play.game.player().x, WALL.x + 15.0);
    assert_eq!(play.game.player().facing, Facing::Left);
}

#[test]
fn walks_towards_a_held_pointer_and_paints() {
    let mut play = Play::with_cat_asleep();
    play.input.pointer = Some((100.0, 360.0));
    play.step_seconds(0.5);
    let player = play.game.player();
    assert_eq!(player.facing, Facing::Left);
    assert!((player.x - 100.0).abs() <= 14.0, "stops near the pointer");
    assert!(player.paint < MAX_PAINT, "a held pointer paints");
}

mod painting {
    use super::*;

    #[test]
    fn uses_up_paint_only_when_it_changes_the_wall() {
        let mut play = Play::new();
        play.input.action = true;
        play.step(1);
        let after_first_stroke = play.game.player().paint;
        assert!(after_first_stroke < MAX_PAINT);

        // Coat after coat, until the paint is as opaque as it gets.
        play.step_seconds(2.0);
        let settled = play.game.player().paint;
        assert!(settled < after_first_stroke);
        assert!(play.game.painted_percent() > 0);
        play.step(10);
        assert_eq!(
            play.game.player().paint,
            settled,
            "painting over settled paint is free"
        );
    }

    #[test]
    fn does_not_paint_with_an_empty_brush() {
        let mut play = Play::new();
        play.game.player_mut().paint = 0.0;
        play.input.action = true;
        play.step(10);
        assert_eq!(play.game.painted_percent(), 0);
        assert_eq!(play.game.brush_colour(), None);
    }

    #[test]
    fn refills_the_brush_at_the_bucket() {
        let mut play = Play::new();
        play.game.player_mut().paint = 10.0;
        play.game.player_mut().x = BUCKET_X;
        play.step_seconds(0.5);
        assert_eq!(play.game.player().paint, MAX_PAINT);
    }

    #[test]
    fn marks_the_paint_layer_for_upload_only_when_it_changes() {
        let mut play = Play::new();
        assert!(play.game.take_paint_layer_dirty(), "the first upload");
        play.step(1);
        assert!(!play.game.take_paint_layer_dirty());
        play.paint_one_frame();
        assert!(play.game.take_paint_layer_dirty());
        assert!(play.game.paint_layer().rgba().iter().any(|&byte| byte > 0));
    }
}

mod ladder {
    use super::*;

    #[test]
    fn can_be_grabbed_and_carried() {
        let mut play = Play::new();
        play.go_to_ladder();
        play.input.action = true;
        play.step(1);
        assert_eq!(play.game.player().state, PlayerState::MovingLadder);
        assert_eq!(play.take_events(), [Event::LadderGrabbed]);

        let ladder_start = play.game.ladder().x;
        play.input.right = true;
        play.step_seconds(0.5);
        assert!(play.game.ladder().x > ladder_start);
        let offset = play.game.player().x - play.game.ladder().x;
        assert!(
            nearly_equal(offset, LADDER_WIDTH / 2.0),
            "Anubis moves along with the ladder"
        );

        play.input.action = false;
        play.step(1);
        assert_eq!(play.game.player().state, PlayerState::Walking);
        assert_eq!(play.take_events(), [Event::LadderReleased]);
    }

    #[test]
    fn stays_inside_the_wall() {
        let mut play = Play::with_cat_asleep();
        play.go_to_ladder();
        play.input.action = true;
        play.input.right = true;
        play.step_seconds(5.0);
        assert_eq!(play.game.ladder().x, WALL.right() - LADDER_WIDTH);
    }

    #[test]
    fn is_grabbed_by_a_pointer_on_it_but_not_by_one_elsewhere() {
        let mut play = Play::new();
        play.go_to_ladder();
        play.input.pointer = Some((700.0, 360.0));
        play.step(1);
        assert_eq!(play.game.player().state, PlayerState::Walking);

        let mut play = Play::new();
        play.go_to_ladder();
        let x = play.game.player().x;
        play.input.pointer = Some((x, 360.0));
        play.step(1);
        assert_eq!(play.game.player().state, PlayerState::MovingLadder);
    }

    #[test]
    fn can_be_climbed_up_and_down() {
        let mut play = Play::with_cat_asleep();
        play.go_to_ladder();
        play.input.up = true;
        play.step_seconds(0.5);
        assert_eq!(play.game.player().state, PlayerState::Climbing);
        assert!(play.game.player().climb_height > 0.0);
        assert!(play.game.player().facing_wall);
        play.step_seconds(5.0);
        assert_eq!(
            play.game.player().climb_height,
            LADDER_HEIGHT - 5.0,
            "stops at the top"
        );

        play.input.up = false;
        play.input.down = true;
        play.step_seconds(5.0);
        assert_eq!(play.game.player().climb_height, 0.0);
        assert_eq!(play.game.player().state, PlayerState::Walking);
        assert_eq!(
            play.take_events(),
            [Event::ClimbingStarted, Event::ClimbingStopped]
        );
    }
}

mod cat {
    use super::*;

    #[test]
    fn knocks_over_the_bucket_when_nobody_stops_it() {
        let mut play = Play::new();
        play.game.player_mut().x = WALL.x + 15.0;
        play.game.cat_mut().sleep_timer = 0.1;
        play.step_seconds(0.2);
        assert_eq!(play.game.cat().state, CatState::Walking);
        play.step_seconds(6.0);
        assert!(play.game.is_over());
        assert!(play.game.bucket().knocked_over);
        assert_eq!(
            play.take_events(),
            [
                Event::CatWokeUp,
                Event::BucketKnockedOver,
                Event::GameOver(Outcome::Bucket)
            ]
        );

        let elapsed = play.game.elapsed();
        let scene_time = play.game.scene_time();
        play.step(10);
        assert_eq!(play.game.elapsed(), elapsed, "the clock stops");
        assert!(play.game.scene_time() > scene_time, "the scene goes on");
        assert_eq!(
            play.game.bucket().angle,
            -core::f64::consts::FRAC_PI_2,
            "the bucket fell over"
        );
        assert!(play.game.bucket().spill > 0.0);
    }

    #[test]
    fn can_be_carried_back_to_its_bed() {
        let mut play = Play::new();
        play.game.player_mut().x = 450.0;
        play.game.cat_mut().sleep_timer = 0.1;
        play.step_seconds(2.0);
        assert_eq!(play.game.cat().state, CatState::Carried);
        assert_eq!(play.game.player().state, PlayerState::CarryingCat);

        play.input.right = true;
        play.step_seconds(1.0);
        assert_eq!(play.game.cat().state, CatState::Sleeping);
        assert_eq!(play.game.player().state, PlayerState::Walking);
        assert!(play.game.cat().sleep_timer >= play.game.config().cat_sleep_min);
        assert_eq!(
            play.take_events(),
            [Event::CatWokeUp, Event::CatPickedUp, Event::CatInBed]
        );
    }
}

mod restarting {
    use super::*;

    fn ended_game() -> Play {
        let mut play = Play::new();
        play.game.player_mut().x = WALL.x + 15.0;
        play.game.cat_mut().sleep_timer = 0.0;
        play.step_seconds(6.0);
        assert!(play.game.is_over());
        play
    }

    #[test]
    fn starts_again_from_the_beginning() {
        let mut play = ended_game();
        play.game.reset();
        play.step(1);
        let game = &play.game;
        assert!(!game.is_over());
        assert!(!game.bucket().knocked_over);
        assert_eq!(game.cat().state, CatState::Sleeping);
        assert_eq!(game.player().x, 150.0);
        assert_eq!(game.painted_percent(), 0);
    }

    #[test]
    fn has_a_try_again_button() {
        let play = ended_game();
        assert!(play.game.is_retry_button_at(400.0, 297.0));
        assert!(!play.game.is_retry_button_at(100.0, 297.0));
        assert!(
            !Play::new().game.is_retry_button_at(400.0, 297.0),
            "only on the end screen"
        );
    }

    #[test]
    fn needs_a_new_press_to_grab_the_ladder() {
        let mut play = Play::new();
        play.go_to_ladder();
        play.input = Input {
            action: true,
            ..Input::default()
        };
        play.step(1);
        play.game.reset();
        play.go_to_ladder();
        play.step(1);
        assert_eq!(
            play.game.player().state,
            PlayerState::MovingLadder,
            "action held through a restart counts as a new press, as in the JavaScript version"
        );
    }
}
