//! The things in the room: Anubis, the ladder, the cat, its bed and the bucket.

use crate::config::MAX_PAINT;
use crate::layout::WALL;

/// Which way someone looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    /// -1 for left, 1 for right (the `facing` number of the JavaScript version).
    pub fn sign(self) -> f64 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// What Anubis is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerState {
    Walking,
    MovingLadder,
    Climbing,
    CarryingCat,
    /// Sitting cross-legged with the cat on his lap.
    PettingCat,
}

/// Anubis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Centre, in view coordinates.
    pub x: f64,
    /// How far up the ladder Anubis is.
    pub climb_height: f64,
    pub facing: Facing,
    /// Seen from behind while climbing.
    pub facing_wall: bool,
    /// Phase of the walking animation.
    pub walk_cycle: f64,
    pub state: PlayerState,
    /// Paint left on the brush, 0 to [`MAX_PAINT`].
    pub paint: f64,
    /// Seconds since picking up the cat or standing up again.
    pub holding_cat_for: f64,
}

/// Where Anubis starts.
pub const PLAYER_START_X: f64 = 150.0;
/// How close Anubis can walk to either end of the wall.
pub const PLAYER_WALL_MARGIN: f64 = 15.0;

impl Player {
    pub const fn new() -> Self {
        Self {
            x: PLAYER_START_X,
            climb_height: 0.0,
            facing: Facing::Right,
            facing_wall: false,
            walk_cycle: 0.0,
            state: PlayerState::Walking,
            paint: MAX_PAINT,
            holding_cat_for: 0.0,
        }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

/// Width and height of the ladder.
pub const LADDER_WIDTH: f64 = 36.0;
pub const LADDER_HEIGHT: f64 = 310.0;
/// How far the ladder's foot stands below the wall's bottom edge.
pub const LADDER_FOOT_BELOW_WALL: f64 = 6.0;
/// Where the ladder starts.
pub const LADDER_START_X: f64 = 400.0;

/// The ladder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ladder {
    /// Left edge, in view coordinates.
    pub x: f64,
}

impl Ladder {
    pub const fn new() -> Self {
        Self { x: LADDER_START_X }
    }

    pub fn right(&self) -> f64 {
        self.x + LADDER_WIDTH
    }

    pub fn centre(&self) -> f64 {
        self.x + LADDER_WIDTH / 2.0
    }
}

impl Default for Ladder {
    fn default() -> Self {
        Self::new()
    }
}

/// The cat's bed, on the floor.
pub const BED_X: f64 = WALL.x + WALL.width * 0.75;
pub const BED_WIDTH: f64 = 68.0;

/// The paint bucket, on the floor.
pub const BUCKET_X: f64 = WALL.x + WALL.width * 0.25;

/// What the cat is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatState {
    Sleeping,
    /// On its way to the bucket.
    Walking,
    Carried,
}

/// The cat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cat {
    pub x: f64,
    pub facing: Facing,
    pub state: CatState,
    /// Seconds until it wakes up.
    pub sleep_timer: f64,
    /// Phase of the walking animation.
    pub walk_cycle: f64,
}

impl Cat {
    /// A sleeping cat in its bed, waking up after `sleep_timer` seconds.
    pub const fn asleep(sleep_timer: f64) -> Self {
        Self {
            x: BED_X,
            facing: Facing::Left,
            state: CatState::Sleeping,
            sleep_timer,
            walk_cycle: 0.0,
        }
    }
}

/// The paint bucket.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bucket {
    pub knocked_over: bool,
    /// Tilt while falling over, in radians (0 upright, -π/2 on its side).
    pub angle: f64,
    /// Size of the paint puddle, 0 to 1.
    pub spill: f64,
}
