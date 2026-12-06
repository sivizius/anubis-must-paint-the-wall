//! The rules: how the game advances by one step, in the same order as `update`
//! in the JavaScript version.

use core::f64::consts::PI;

use crate::colour::Rgb;
use crate::config::MAX_PAINT;
use crate::game::Game;
use crate::input::{Controls, Input};
use crate::layout::{Rect, WALL};
use crate::outcome::{Event, Outcome};
use crate::paint_layer::Coat;
use crate::world::{
    BED_X, BUCKET_X, CatState, Facing, LADDER_HEIGHT, LADDER_WIDTH, PLAYER_WALL_MARGIN, PlayerState,
};

/// How fast the bucket tips over (radians per second) and how far.
const BUCKET_FALL_SPEED: f64 = 5.5;
const BUCKET_LYING_ANGLE: f64 = -PI / 2.0;
/// The paint starts to spill once the bucket is tilted this far.
const BUCKET_SPILL_ANGLE: f64 = -PI * 0.35;
const BUCKET_SPILL_SPEED: f64 = 1.4;

/// Anubis can grab the ladder this close to its centre…
const LADDER_GRAB_DISTANCE: f64 = 24.0;
/// …or by holding the pointer on it, this far to the side at most…
const LADDER_POINTER_MARGIN: f64 = 10.0;
/// …and this close to him.
const LADDER_POINTER_REACH: f64 = 26.0;
/// How far Anubis can lean to the sides while on the ladder.
const CLIMB_SIDE_REACH: f64 = 4.0;
/// The topmost rung he can climb to, below the ladder's top.
const CLIMB_TOP_MARGIN: f64 = 5.0;

/// Speed of the walking animations, per second.
const WALK_CYCLE_SPEED: f64 = 13.0;
const LADDER_WALK_CYCLE_SPEED: f64 = 10.0;
const CAT_WALK_CYCLE_SPEED: f64 = 12.0;

/// Anubis picks up the walking cat this close to it.
const CAT_PICK_UP_DISTANCE: f64 = 34.0;
/// The cat knocks over the bucket this close to it.
const CAT_BUCKET_DISTANCE: f64 = 20.0;
/// The carried cat goes to bed this close to it.
const CAT_BED_DISTANCE: f64 = 38.0;
/// Anubis refills the brush this close to the bucket.
const REFILL_DISTANCE: f64 = 38.0;

/// The brush is held this far in front of Anubis…
const BRUSH_REACH: f64 = 20.0;
/// …and this high above his feet, standing or on the ladder.
const BRUSH_HEIGHT_ON_GROUND: f64 = 56.0;
const BRUSH_HEIGHT_CLIMBING: f64 = 48.0;
/// The most opaque a single coat can be.
const MAX_COAT_ALPHA: f64 = 0.6;

/// Where the brush is, in wall-local coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushPosition {
    pub on_ground: bool,
    pub x: f64,
    pub y: f64,
}

impl Game {
    /// Advances the game by `dt` seconds; returns the events of this step.
    pub fn update(&mut self, dt: f64, input: &Input) -> &[Event] {
        self.events.clear();
        if self.paused {
            return &self.events;
        }
        self.scene_time += dt;
        self.update_bucket(dt);
        if self.is_over() {
            return &self.events;
        }

        self.advance_day(dt);
        if self.elapsed >= self.config.day_length {
            self.end_game(Outcome::Night);
            return &self.events;
        }
        let controls = Controls::read(input, &mut self.was_acting, &self.player);
        self.update_player(dt, &controls, input);
        self.update_cat(dt);
        self.update_delighted_cat(dt);
        self.refill_brush(dt);
        if controls.action {
            self.paint_wall(dt);
        }
        &self.events
    }

    /// The day goes on, unless Ra holds the sun.
    fn advance_day(&mut self, dt: f64) {
        if !self.secrets.hold_sun(dt) {
            self.elapsed += dt;
        }
    }

    fn end_game(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
        self.events.push(Event::GameOver(outcome));
    }

    fn update_bucket(&mut self, dt: f64) {
        let bucket = &mut self.bucket;
        if !bucket.knocked_over {
            return;
        }
        bucket.angle = (bucket.angle - BUCKET_FALL_SPEED * dt).max(BUCKET_LYING_ANGLE);
        if bucket.angle <= BUCKET_SPILL_ANGLE {
            bucket.spill = (bucket.spill + BUCKET_SPILL_SPEED * dt).min(1.0);
        }
    }

    fn knock_over_bucket(&mut self) {
        self.bucket.knocked_over = true;
        self.events.push(Event::BucketKnockedOver);
        self.end_game(Outcome::Bucket);
    }

    // ---- Anubis ---------------------------------------------------------------

    fn update_player(&mut self, dt: f64, controls: &Controls, input: &Input) {
        self.update_grab_ladder(controls, input);
        match self.player.state {
            PlayerState::Walking => self.update_walking(dt, controls),
            PlayerState::CarryingCat => self.update_carrying_cat(dt, controls),
            PlayerState::PettingCat => self.update_petting_cat(dt, controls),
            PlayerState::MovingLadder => self.update_moving_ladder(dt, controls),
            PlayerState::Climbing => self.update_climbing(dt, controls),
        }
    }

    fn update_grab_ladder(&mut self, controls: &Controls, input: &Input) {
        let player = &mut self.player;
        let ladder = &self.ladder;
        let near_ladder = (player.x - ladder.centre()).abs() < LADDER_GRAB_DISTANCE;
        let pointer_on_ladder = input.pointer.is_some_and(|(x, _)| {
            x >= ladder.x - LADDER_POINTER_MARGIN
                && x <= ladder.right() + LADDER_POINTER_MARGIN
                && (x - player.x).abs() <= LADDER_POINTER_REACH
        });

        if player.state == PlayerState::Walking
            && controls.action_pressed
            && near_ladder
            && (input.pointer.is_none() || pointer_on_ladder)
        {
            player.state = PlayerState::MovingLadder;
            player.facing_wall = false;
            self.events.push(Event::LadderGrabbed);
        } else if player.state == PlayerState::MovingLadder && !controls.action {
            player.state = PlayerState::Walking;
            self.events.push(Event::LadderReleased);
        }
    }

    fn update_walking(&mut self, dt: f64, controls: &Controls) {
        let player = &mut self.player;
        player.facing_wall = false;
        let speed = if player.state == PlayerState::CarryingCat {
            self.config.player_speed * self.config.carry_speed_mult
        } else {
            self.config.player_speed
        };
        let old_x = player.x;
        if controls.left {
            player.x -= speed * dt;
            player.facing = Facing::Left;
        }
        if controls.right {
            player.x += speed * dt;
            player.facing = Facing::Right;
        }
        player.x = player.x.clamp(
            WALL.x + PLAYER_WALL_MARGIN,
            WALL.right() - PLAYER_WALL_MARGIN,
        );
        player.walk_cycle = if player.x == old_x {
            0.0
        } else {
            player.walk_cycle + dt * WALK_CYCLE_SPEED
        };

        let ladder = &self.ladder;
        let on_ladder = player.x > ladder.x && player.x < ladder.right();
        if player.state == PlayerState::Walking && controls.up && on_ladder {
            player.state = PlayerState::Climbing;
            player.facing_wall = true;
            player.walk_cycle = 0.0;
            player.x = ladder.centre();
            self.events.push(Event::ClimbingStarted);
        }
    }

    fn update_moving_ladder(&mut self, dt: f64, controls: &Controls) {
        let player = &mut self.player;
        let ladder = &mut self.ladder;
        let step = self.config.player_speed * self.config.ladder_move_mult * dt;
        let mut dx = 0.0;
        if controls.left {
            dx -= step;
            player.facing = Facing::Left;
        }
        if controls.right {
            dx += step;
            player.facing = Facing::Right;
        }
        let new_x = (ladder.x + dx).clamp(WALL.x, WALL.right() - LADDER_WIDTH);
        player.walk_cycle = if new_x == ladder.x {
            0.0
        } else {
            player.walk_cycle + dt * LADDER_WALK_CYCLE_SPEED
        };
        player.x += new_x - ladder.x;
        ladder.x = new_x;
    }

    fn update_climbing(&mut self, dt: f64, controls: &Controls) {
        let config = &self.config;
        let player = &mut self.player;
        if controls.up {
            player.climb_height += config.climb_speed * dt;
            player.facing_wall = true;
        }
        if controls.down {
            player.climb_height -= config.climb_speed * dt;
            player.facing_wall = true;
        }
        if controls.left {
            player.x -= config.climb_side_speed * dt;
            player.facing = Facing::Left;
            player.facing_wall = false;
        }
        if controls.right {
            player.x += config.climb_side_speed * dt;
            player.facing = Facing::Right;
            player.facing_wall = false;
        }
        player.x = player.x.clamp(
            self.ladder.x - CLIMB_SIDE_REACH,
            self.ladder.right() + CLIMB_SIDE_REACH,
        );
        player.climb_height = player
            .climb_height
            .clamp(0.0, LADDER_HEIGHT - CLIMB_TOP_MARGIN);

        if player.climb_height == 0.0 && controls.down {
            player.state = PlayerState::Walking;
            player.facing_wall = false;
            self.events.push(Event::ClimbingStopped);
        }
    }

    /// Holding the cat long enough, Anubis sits down to pet it as soon as he stands still.
    fn update_carrying_cat(&mut self, dt: f64, controls: &Controls) {
        self.player.holding_cat_for += dt;
        self.update_walking(dt, controls);
        if self.player.holding_cat_for >= self.config.pet_cat_after && !controls.is_moving() {
            self.player.state = PlayerState::PettingCat;
            self.player.walk_cycle = 0.0;
            self.events.push(Event::PettingStarted);
        }
    }

    /// Any movement makes him stand up again, still holding the cat.
    fn update_petting_cat(&mut self, dt: f64, controls: &Controls) {
        if !controls.is_moving() {
            return;
        }
        self.player.state = PlayerState::CarryingCat;
        self.player.holding_cat_for = 0.0;
        self.events.push(Event::PettingStopped);
        self.update_walking(dt, controls);
    }

    // ---- The cat --------------------------------------------------------------

    fn update_cat(&mut self, dt: f64) {
        match self.cat.state {
            CatState::Sleeping => self.update_sleeping_cat(dt),
            CatState::Walking => self.update_walking_cat(dt),
            CatState::Carried => self.update_carried_cat(),
        }
    }

    fn update_sleeping_cat(&mut self, dt: f64) {
        let cat = &mut self.cat;
        cat.x = BED_X;
        cat.sleep_timer -= dt;
        if cat.sleep_timer <= 0.0 && !self.bucket.knocked_over {
            cat.state = CatState::Walking;
            cat.facing = Facing::Left;
            self.events.push(Event::CatWokeUp);
        }
    }

    /// The cat walks towards the bucket. Anubis can pick it up on the way.
    fn update_walking_cat(&mut self, dt: f64) {
        let cat = &mut self.cat;
        let player = &mut self.player;
        cat.x -= self.config.cat_speed * dt;
        cat.walk_cycle += dt * CAT_WALK_CYCLE_SPEED;
        if player.state == PlayerState::Walking && (player.x - cat.x).abs() < CAT_PICK_UP_DISTANCE {
            cat.state = CatState::Carried;
            player.state = PlayerState::CarryingCat;
            player.holding_cat_for = 0.0;
            self.events.push(Event::CatPickedUp);
        } else if cat.x <= BUCKET_X + CAT_BUCKET_DISTANCE {
            cat.x = BUCKET_X + CAT_BUCKET_DISTANCE;
            self.knock_over_bucket();
        }
    }

    fn update_carried_cat(&mut self) {
        self.cat.x = self.player.x;
        self.cat.facing = self.player.facing;
        if self.player.state == PlayerState::CarryingCat
            && (self.player.x - BED_X).abs() < CAT_BED_DISTANCE
        {
            self.put_cat_to_bed();
            self.player.state = PlayerState::Walking;
        }
    }

    fn put_cat_to_bed(&mut self) {
        let sleep_timer = self.random_sleep_duration();
        let cat = &mut self.cat;
        cat.x = BED_X;
        cat.state = CatState::Sleeping;
        cat.facing = Facing::Left;
        cat.sleep_timer = sleep_timer;
        self.events.push(Event::CatInBed);
    }

    // ---- Paint ----------------------------------------------------------------

    fn refill_brush(&mut self, dt: f64) {
        let player = &mut self.player;
        let at_bucket = (player.x - BUCKET_X).abs() < REFILL_DISTANCE;
        if !self.bucket.knocked_over
            && player.state == PlayerState::Walking
            && at_bucket
            && player.paint < MAX_PAINT
        {
            player.paint = (player.paint + self.config.refill_rate * dt).min(MAX_PAINT);
        }
    }

    /// Where the brush is, in wall-local coordinates.
    pub fn brush_position(&self) -> BrushPosition {
        let player = &self.player;
        let on_ground = player.state != PlayerState::Climbing;
        let height = if on_ground {
            BRUSH_HEIGHT_ON_GROUND
        } else {
            BRUSH_HEIGHT_CLIMBING
        };
        BrushPosition {
            on_ground,
            x: (player.x + player.facing.sign() * BRUSH_REACH - WALL.x).clamp(0.0, WALL.width),
            y: (WALL.height - height - player.climb_height).clamp(0.0, WALL.height),
        }
    }

    /// The colour on the bristles: whatever the brush would paint right now, or `None` when it is empty.
    pub fn brush_colour(&self) -> Option<Rgb> {
        (self.player.paint > 0.0).then(|| self.current_paint().colour_at(self.brush_position().y))
    }

    fn paint_wall(&mut self, dt: f64) {
        let can_paint = matches!(
            self.player.state,
            PlayerState::Walking | PlayerState::Climbing
        );
        if !can_paint || self.player.paint <= 0.0 {
            return;
        }

        let radius = self.config.brush_radius;
        let brush = self.brush_position();
        // On the ground, the brush reaches down to the floor.
        let stroke_height = if brush.on_ground {
            WALL.height - (brush.y - radius)
        } else {
            radius * 2.0
        };
        let coat = Coat {
            area: Rect::new(
                brush.x - radius,
                brush.y - radius,
                radius * 2.0,
                stroke_height,
            ),
            paint: self.current_paint(),
            alpha: (dt * self.config.paint_coat_rate).min(MAX_COAT_ALPHA),
            ladder_x: self.ladder.x,
            ladder_gap: self.config.ladder_gap,
        };

        // Only use up paint if the stroke actually changed something.
        if self.paint_layer.apply(&coat) {
            self.player.paint = (self.player.paint - self.config.paint_drain_rate * dt).max(0.0);
            self.painted_percent = self
                .paint_layer
                .painted_percent(self.config.coverage_tolerance);
            if self.painted_percent >= 100 {
                self.end_game(Outcome::Won);
            }
        }
    }
}
