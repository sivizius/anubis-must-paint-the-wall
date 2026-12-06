//! Petting the cat, as in `test/pet.test.mjs`.

use game_core::{CatState, Event, PlayerState};

use super::{Play, seconds};

/// A game in which Anubis has just picked up the cat, away from its bed.
fn holding_the_cat() -> Play {
    let mut play = Play::new();
    play.game.player_mut().x = 300.0;
    play.game.cat_mut().sleep_timer = 0.0;
    for _ in 0..seconds(10.0) {
        if play.game.cat().state == CatState::Carried {
            break;
        }
        play.step(1);
    }
    assert_eq!(play.game.cat().state, CatState::Carried);
    play.take_events();
    play
}

#[test]
fn starts_after_holding_the_cat_for_30_seconds() {
    let mut play = holding_the_cat();
    play.step_seconds(29.0);
    assert_eq!(play.game.player().state, PlayerState::CarryingCat);
    play.step_seconds(1.5);
    assert_eq!(play.game.player().state, PlayerState::PettingCat);
    assert_eq!(play.game.cat().state, CatState::Carried);
    assert_eq!(play.take_events(), [Event::PettingStarted]);
}

#[test]
fn waits_until_anubis_stands_still() {
    let mut play = holding_the_cat();
    play.input.left = true; // walking towards the left wall and on along it
    play.step_seconds(31.0);
    assert_eq!(play.game.player().state, PlayerState::CarryingCat);
    play.input.left = false;
    play.step(1);
    assert_eq!(play.game.player().state, PlayerState::PettingCat);
}

#[test]
fn stands_up_and_keeps_the_cat_when_told_to_move() {
    type Direction = fn(&mut Play) -> &mut bool;
    let directions: [(&str, Direction); 4] = [
        ("left", |play| &mut play.input.left),
        ("right", |play| &mut play.input.right),
        ("up", |play| &mut play.input.up),
        ("down", |play| &mut play.input.down),
    ];
    for (name, direction) in directions {
        let mut play = holding_the_cat();
        play.step_seconds(31.0);
        assert_eq!(play.game.player().state, PlayerState::PettingCat);
        play.take_events();

        *direction(&mut play) = true;
        play.step(1);
        assert_eq!(play.game.player().state, PlayerState::CarryingCat, "{name}");
        assert_eq!(play.game.cat().state, CatState::Carried, "{name}");
        assert_eq!(play.take_events(), [Event::PettingStopped], "{name}");

        *direction(&mut play) = false;
        play.step_seconds(5.0);
        assert_eq!(
            play.game.player().state,
            PlayerState::CarryingCat,
            "{name}: the 30 seconds start again"
        );
    }
}

#[test]
fn can_still_bring_the_cat_to_bed_afterwards() {
    let mut play = holding_the_cat();
    play.step_seconds(31.0);
    play.input.right = true;
    play.step_seconds(3.0);
    assert_eq!(play.game.cat().state, CatState::Sleeping);
    assert_eq!(play.game.player().state, PlayerState::Walking);
}

#[test]
fn does_not_stop_the_day() {
    let mut play = holding_the_cat();
    play.step_seconds(31.0);
    let before = play.game.elapsed();
    play.step_seconds(2.0);
    assert!(play.game.elapsed() > before + 1.9);
}
