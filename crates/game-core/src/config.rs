//! Tuning values of the game (`CFG` in the JavaScript version).

/// The most paint a brush can hold.
pub const MAX_PAINT: f64 = 100.0;

/// Tuning values; speeds are in view units per second, times in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// How long a whole day lasts: from before sunrise until the night is complete.
    pub day_length: f64,
    pub player_speed: f64,
    pub climb_speed: f64,
    pub climb_side_speed: f64,
    /// Speed factor while carrying the ladder.
    pub ladder_move_mult: f64,
    /// Speed factor while carrying the cat.
    pub carry_speed_mult: f64,
    /// After holding the cat this long, Anubis sits down to pet it.
    pub pet_cat_after: f64,
    pub cat_speed: f64,
    pub cat_sleep_min: f64,
    pub cat_sleep_max: f64,
    /// Opacity of one coat of paint per second (capped per frame).
    pub paint_coat_rate: f64,
    /// Paint used up per second while a stroke changes the wall.
    pub paint_drain_rate: f64,
    /// Paint refilled per second at the bucket.
    pub refill_rate: f64,
    pub brush_radius: f64,
    /// The strip at either side of the ladder that the brush can still reach behind it.
    pub ladder_gap: f64,
    /// Fraction of the wall that may stay unpainted for 100 %.
    pub coverage_tolerance: f64,
    /// How long the sun stands still when Ra halts it (a secret, once per game).
    pub sun_halt_duration: f64,
}

impl Config {
    /// The values of the JavaScript version.
    pub const DEFAULT: Self = Self {
        day_length: 300.0,
        player_speed: 220.0,
        climb_speed: 170.0,
        climb_side_speed: 95.0,
        ladder_move_mult: 0.75,
        carry_speed_mult: 0.9,
        pet_cat_after: 30.0,
        cat_speed: 80.0,
        cat_sleep_min: 6.0,
        cat_sleep_max: 12.0,
        paint_coat_rate: 8.5,
        paint_drain_rate: 22.0,
        refill_rate: 300.0,
        brush_radius: 22.0,
        ladder_gap: 6.0,
        coverage_tolerance: 0.04,
        sun_halt_duration: 15.0,
    };
}

impl Default for Config {
    fn default() -> Self {
        Self::DEFAULT
    }
}
