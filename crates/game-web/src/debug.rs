//! The debug API for the browser tools (playtest, GIF recorder, parity check),
//! as `window.anubis`. Not meant for players. See `docs/adr/0001-rust-wasm.md`,
//! section 6. Names and values follow the JavaScript version's state.
//!
//! - `anubis.state()`: the state as a plain object:
//!   `{ player: { x, climbHeight, state, facing, facingWall, paint, holdingCatFor },
//!      ladder: { x, width, height }, cat: { x, state, facing, sleepTimer },
//!      bucket: { x, knockedOver, angle, spill }, bed: { x, width },
//!      game: { over, outcome, elapsed, dayProgress, paintedPercent, sceneTime, paused,
//!              sunHaltLeft, rasHelp, catDelight },
//!      paint: { id, customColor }, config: { dayLength, catSleepMin, … }, input }`.
//!   `state` is e.g. `"walking"`, `"moving-ladder"`; `facing` is 1 (right) or -1;
//!   `outcome` is `null`, `"won"`, `"bucket"` or `"night"`. `input` is the input in
//!   effect (`{ left, right, up, down, action, pointer, actionHeld }`, injected or real).
//! - `anubis.set(patch)`: changes the state for tests, e.g.
//!   `{ elapsed: 200, cat: { sleepTimer: Infinity }, config: { dayLength: Infinity } }`.
//!   Accepts `elapsed`, `player: { x, climbHeight, paint, holdingCatFor }`,
//!   `ladder: { x }`, `cat: { x, sleepTimer }` and every number in `config`.
//! - `anubis.setInput(input)`: overrides the real input until `anubis.setInput(null)`;
//!   `input` is `{ left, right, up, down, action, pointer: { x, y } }` (all optional).
//! - `anubis.events()`: the events since the last call, oldest first, as
//!   `{ type: "cat-woke-up", elapsed }` (`type: "game-over"` also has `outcome`).
//! - `anubis.step(steps)`: advances the game by `steps` steps of 1/60 s, without drawing.
//! - `anubis.reset()`, `anubis.selectPaint(id)` (returns whether `id` exists),
//!   `anubis.cyclePaint(step)`: like the player's controls, saving the paint selection.
//! - `anubis.paintLayer()`: the paint on the wall as RGBA bytes, 680 × 350 pixels.
//! - `anubis.audio()`: the sound, as `{ context, music, effects, section, purring,
//!   samplesLoaded, melodiesLoaded, log }`: `context` is `null` before the first
//!   gesture, else e.g. `"running"`; `section` is `"day"`, `"dusk"` or `null` (no music);
//!   `log` lists what started playing since the last call, e.g. `"meow-3"`.
//! - `anubis.pause()`, `anubis.resume()`: like the pause key (`state().game.paused`).
//! - `anubis.deepPress(x, y)`: a deep press at view position (`x`, `y`), as from
//!   Force Touch, a pen or a pressure-sensitive screen; returns the type of the
//!   event it caused (`"cat-delighted"`, `"ra-halted-the-sun"`) or `null`.
//!   `state().game.catDelight` is the delighted cat's progress (0 to 1) or `null`.

use game_core::world::{BED_WIDTH, BUCKET_X, LADDER_HEIGHT, LADDER_WIDTH};
use game_core::{CatState, Config, Event, Input, Outcome, PaintId, PlayerState};
use js_sys::{Array, Object, Reflect};
use wasm_bindgen::prelude::*;
use web_sys::Window;

use crate::app::{App, with_app};

/// The most events kept until `anubis.events()` collects them.
const MAX_RECORDED_EVENTS: usize = 1024;

/// What the debug API keeps in the app.
#[derive(Debug, Default)]
pub struct DebugState {
    /// Input injected by `anubis.setInput`, replacing the real input.
    pub input: Option<Input>,
    /// Events not yet collected, with the time of day they happened at.
    events: Vec<(Event, f64)>,
}

impl DebugState {
    pub fn record(&mut self, event: Event, elapsed: f64) {
        if self.events.len() < MAX_RECORDED_EVENTS {
            self.events.push((event, elapsed));
        }
    }
}

// ---- Names, as in the JavaScript version ---------------------------------------------

fn player_state_name(state: PlayerState) -> &'static str {
    match state {
        PlayerState::Walking => "walking",
        PlayerState::MovingLadder => "moving-ladder",
        PlayerState::Climbing => "climbing",
        PlayerState::CarryingCat => "carrying-cat",
        PlayerState::PettingCat => "petting-cat",
    }
}

fn cat_state_name(state: CatState) -> &'static str {
    match state {
        CatState::Sleeping => "sleeping",
        CatState::Walking => "walking",
        CatState::Carried => "carried",
    }
}

fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Won => "won",
        Outcome::Bucket => "bucket",
        Outcome::Night => "night",
    }
}

fn event_name(event: Event) -> &'static str {
    match event {
        Event::CatWokeUp => "cat-woke-up",
        Event::CatPickedUp => "cat-picked-up",
        Event::CatInBed => "cat-in-bed",
        Event::PettingStarted => "petting-started",
        Event::PettingStopped => "petting-stopped",
        Event::BucketKnockedOver => "bucket-knocked-over",
        Event::LadderGrabbed => "ladder-grabbed",
        Event::LadderReleased => "ladder-released",
        Event::ClimbingStarted => "climbing-started",
        Event::ClimbingStopped => "climbing-stopped",
        Event::GameOver(_) => "game-over",
        Event::CatDelighted => "cat-delighted",
        Event::RaHaltedTheSun => "ra-halted-the-sun",
    }
}

/// The numbers in [`Config`], by their names in the JavaScript version.
type ConfigField = (&'static str, fn(&mut Config) -> &mut f64);
const CONFIG_FIELDS: [ConfigField; 16] = [
    ("dayLength", |config| &mut config.day_length),
    ("playerSpeed", |config| &mut config.player_speed),
    ("climbSpeed", |config| &mut config.climb_speed),
    ("climbSideSpeed", |config| &mut config.climb_side_speed),
    ("ladderMoveMult", |config| &mut config.ladder_move_mult),
    ("carrySpeedMult", |config| &mut config.carry_speed_mult),
    ("petCatAfter", |config| &mut config.pet_cat_after),
    ("catSpeed", |config| &mut config.cat_speed),
    ("catSleepMin", |config| &mut config.cat_sleep_min),
    ("catSleepMax", |config| &mut config.cat_sleep_max),
    ("paintCoatRate", |config| &mut config.paint_coat_rate),
    ("paintDrainRate", |config| &mut config.paint_drain_rate),
    ("refillRate", |config| &mut config.refill_rate),
    ("brushRadius", |config| &mut config.brush_radius),
    ("ladderGap", |config| &mut config.ladder_gap),
    ("coverageTolerance", |config| &mut config.coverage_tolerance),
];

// ---- Plain JavaScript objects ---------------------------------------------------------

/// Builds a plain object, member by member.
struct ObjectBuilder(Object);

impl ObjectBuilder {
    fn new() -> Self {
        Self(Object::new())
    }

    fn with(self, key: &str, value: impl Into<JsValue>) -> Self {
        let _ = Reflect::set(&self.0, &key.into(), &value.into());
        self
    }

    fn build(self) -> JsValue {
        self.0.into()
    }
}

/// A member of a JavaScript object, if it is present (not `undefined` or `null`).
fn member(object: &JsValue, key: &str) -> Option<JsValue> {
    if !object.is_object() {
        return None;
    }
    Reflect::get(object, &key.into())
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

fn number(object: &JsValue, key: &str) -> Option<f64> {
    member(object, key)?.as_f64()
}

fn flag(object: &JsValue, key: &str) -> bool {
    member(object, key).is_some_and(|value| value.is_truthy())
}

/// Sets `target` to the number `object[key]`, if there is one.
fn set_number(target: &mut f64, object: &JsValue, key: &str) {
    if let Some(value) = number(object, key) {
        *target = value;
    }
}

// ---- The state ----------------------------------------------------------------------

fn state(app: &mut App) -> JsValue {
    let game = &app.game;
    let player = game.player();
    let cat = game.cat();
    let bucket = game.bucket();
    let selection = game.paint_selection();
    let mut config = *game.config();
    let config_object = CONFIG_FIELDS
        .iter()
        .fold(ObjectBuilder::new(), |object, (name, field)| {
            object.with(name, *field(&mut config))
        });
    ObjectBuilder::new()
        .with(
            "player",
            ObjectBuilder::new()
                .with("x", player.x)
                .with("climbHeight", player.climb_height)
                .with("state", player_state_name(player.state))
                .with("facing", player.facing.sign())
                .with("facingWall", player.facing_wall)
                .with("paint", player.paint)
                .with("holdingCatFor", player.holding_cat_for)
                .build(),
        )
        .with(
            "ladder",
            ObjectBuilder::new()
                .with("x", game.ladder().x)
                .with("width", LADDER_WIDTH)
                .with("height", LADDER_HEIGHT)
                .build(),
        )
        .with(
            "cat",
            ObjectBuilder::new()
                .with("x", cat.x)
                .with("state", cat_state_name(cat.state))
                .with("facing", cat.facing.sign())
                .with("sleepTimer", cat.sleep_timer)
                .build(),
        )
        .with(
            "bucket",
            ObjectBuilder::new()
                .with("x", BUCKET_X)
                .with("knockedOver", bucket.knocked_over)
                .with("angle", bucket.angle)
                .with("spill", bucket.spill)
                .build(),
        )
        .with(
            "bed",
            ObjectBuilder::new()
                .with("x", game_core::world::BED_X)
                .with("width", BED_WIDTH)
                .build(),
        )
        .with(
            "game",
            ObjectBuilder::new()
                .with("over", game.is_over())
                .with(
                    "outcome",
                    game.outcome()
                        .map_or(JsValue::NULL, |outcome| outcome_name(outcome).into()),
                )
                .with("elapsed", game.elapsed())
                .with("dayProgress", game.day_progress())
                .with("paintedPercent", game.painted_percent())
                .with("sceneTime", game.scene_time())
                .with("paused", game.is_paused())
                .with("sunHaltLeft", game.sun_halt_left())
                .with("rasHelp", game.had_ras_help())
                .with(
                    "catDelight",
                    game.cat_delight().map_or(JsValue::NULL, JsValue::from),
                )
                .build(),
        )
        .with(
            "paint",
            ObjectBuilder::new()
                .with("id", selection.id.as_str())
                .with("customColor", selection.custom_colour.to_string())
                .build(),
        )
        .with("config", config_object.build())
        .with(
            "input",
            input_object(&app.game_input(), app.is_action_held()),
        )
        .build()
}

/// The input in effect, injected or real.
fn input_object(input: &Input, action_held: bool) -> JsValue {
    let pointer = input.pointer.map_or(JsValue::NULL, |(x, y)| {
        ObjectBuilder::new().with("x", x).with("y", y).build()
    });
    ObjectBuilder::new()
        .with("left", input.left)
        .with("right", input.right)
        .with("up", input.up)
        .with("down", input.down)
        .with("action", input.action)
        .with("pointer", pointer)
        .with("actionHeld", action_held)
        .build()
}

fn apply_patch(app: &mut App, patch: &JsValue) {
    let game = &mut app.game;
    if let Some(elapsed) = number(patch, "elapsed") {
        game.set_elapsed(elapsed);
    }
    if let Some(player_patch) = member(patch, "player") {
        let player = game.player_mut();
        set_number(&mut player.x, &player_patch, "x");
        set_number(&mut player.climb_height, &player_patch, "climbHeight");
        set_number(&mut player.paint, &player_patch, "paint");
        set_number(&mut player.holding_cat_for, &player_patch, "holdingCatFor");
    }
    if let Some(ladder_patch) = member(patch, "ladder") {
        set_number(&mut game.ladder_mut().x, &ladder_patch, "x");
    }
    if let Some(cat_patch) = member(patch, "cat") {
        let cat = game.cat_mut();
        set_number(&mut cat.x, &cat_patch, "x");
        set_number(&mut cat.sleep_timer, &cat_patch, "sleepTimer");
    }
    if let Some(config_patch) = member(patch, "config") {
        let config = game.config_mut();
        for (name, field) in CONFIG_FIELDS {
            set_number(field(config), &config_patch, name);
        }
    }
}

/// Reads an `Input`-like object; `null` or `undefined` give `None` (the real input again).
fn parse_input(input: &JsValue) -> Option<Input> {
    if !input.is_object() {
        return None;
    }
    let pointer = member(input, "pointer")
        .and_then(|pointer| Some((number(&pointer, "x")?, number(&pointer, "y")?)));
    Some(Input {
        left: flag(input, "left"),
        right: flag(input, "right"),
        up: flag(input, "up"),
        down: flag(input, "down"),
        action: flag(input, "action"),
        pointer,
    })
}

fn take_events(app: &mut App) -> Array {
    app.debug
        .events
        .drain(..)
        .map(|(event, elapsed)| {
            let object = ObjectBuilder::new()
                .with("type", event_name(event))
                .with("elapsed", elapsed);
            match event {
                Event::GameOver(outcome) => object.with("outcome", outcome_name(outcome)),
                _ => object,
            }
            .build()
        })
        .collect()
}

// ---- `window.anubis` ------------------------------------------------------------------

/// `window.anubis`: see the module's documentation.
#[wasm_bindgen]
pub struct AnubisDebugApi;

#[wasm_bindgen]
impl AnubisDebugApi {
    pub fn state(&self) -> JsValue {
        with_app(state).unwrap_or(JsValue::NULL)
    }

    pub fn set(&self, patch: JsValue) {
        with_app(|app| apply_patch(app, &patch));
    }

    #[wasm_bindgen(js_name = setInput)]
    pub fn set_input(&self, input: JsValue) {
        with_app(|app| app.debug.input = parse_input(&input));
    }

    pub fn events(&self) -> Array {
        with_app(take_events).unwrap_or_default()
    }

    pub fn step(&self, steps: u32) {
        with_app(|app| app.step(steps));
    }

    pub fn reset(&self) {
        with_app(App::restart);
    }

    #[wasm_bindgen(js_name = selectPaint)]
    pub fn select_paint(&self, id: &str) -> bool {
        let Some(paint) = PaintId::from_key(id) else {
            return false;
        };
        with_app(|app| app.select_paint(paint)).is_some()
    }

    #[wasm_bindgen(js_name = cyclePaint)]
    pub fn cycle_paint(&self, step: i32) {
        with_app(|app| app.cycle_paint(step));
    }

    pub fn pause(&self) {
        with_app(App::pause);
    }

    pub fn resume(&self) {
        with_app(|app| app.game.resume());
    }

    #[wasm_bindgen(js_name = deepPress)]
    pub fn deep_press(&self, x: f64, y: f64) -> JsValue {
        with_app(|app| app.deep_press((x, y)))
            .flatten()
            .map_or(JsValue::NULL, |event| event_name(event).into())
    }

    #[wasm_bindgen(js_name = paintLayer)]
    pub fn paint_layer(&self) -> Vec<u8> {
        with_app(|app| app.game.paint_layer().rgba().to_vec()).unwrap_or_default()
    }

    pub fn audio(&self) -> JsValue {
        with_app(|app| app.audio.debug_state()).unwrap_or(JsValue::NULL)
    }
}

/// Installs the debug API as `window.anubis`.
pub fn install(window: &Window) -> Result<(), JsValue> {
    Reflect::set(window, &"anubis".into(), &AnubisDebugApi.into())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::Facing;

    #[test]
    fn config_fields_have_unique_names() {
        let mut names: Vec<_> = CONFIG_FIELDS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CONFIG_FIELDS.len());
    }

    #[test]
    fn config_fields_reach_every_value() {
        let mut config = Config::DEFAULT;
        for (index, (_, field)) in CONFIG_FIELDS.iter().enumerate() {
            *field(&mut config) = index as f64 + 1000.0;
        }
        assert_eq!(config.day_length, 1000.0);
        assert_eq!(config.coverage_tolerance, 1015.0);
        assert_eq!(config.cat_sleep_max, 1009.0);
    }

    #[test]
    fn events_keep_their_javascript_names() {
        assert_eq!(event_name(Event::CatWokeUp), "cat-woke-up");
        assert_eq!(event_name(Event::GameOver(Outcome::Won)), "game-over");
        assert_eq!(event_name(Event::RaHaltedTheSun), "ra-halted-the-sun");
        assert_eq!(
            player_state_name(PlayerState::MovingLadder),
            "moving-ladder"
        );
        assert_eq!(cat_state_name(CatState::Carried), "carried");
        assert_eq!(Facing::Left.sign(), -1.0);
    }
}
