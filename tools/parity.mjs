#!/usr/bin/env node
// Accepted differences (v1.1.0): with repeated coats, the browser canvas never
// quite settles (Chromium stops at 249/255 opacity and its rounding keeps changing
// pixels), so the JavaScript version keeps using up paint when repainting an
// already fully painted area. The Rust version reaches a stable colour, after
// which repainting with the same colour is free, as the game's rules say. This
// shows in the scenarios "repainting", "won-by-many-strokes" (Rust finishes a
// little sooner) and "won-with-huge-brush" (the JavaScript version stays at 98%).
// The JavaScript version is the one that deviated; these are not Rust bugs.
// The parity check between the JavaScript version and the Rust/WebAssembly
// version (docs/adr/0001-rust-wasm.md, section 6): plays the same scripted
// scenarios on both, in headless Chromium, and compares the gameplay after
// every frame (see "What counts as the same" below). Fails if any scenario differs.
//
//   node tools/parity.mjs [scenario...] [--rust-site DIR] [--dump DIR]
//
// `--dump DIR` writes the traces of both versions to DIR/<scenario>.<version>.json.
//
// The Rust version is the site from `nix build .#wasm` (`make parity` builds it).
//
// The scripts run inside the page, on the driver of tools/game-driver.mjs, and
// decide their input from the state of their own version. As long as both
// versions agree, they get the same input; the input is part of the compared
// state, so the check notices if they do not. The two versions
// use different random number generators, so every scenario sets the cat's
// timers explicitly (catSleepMin = catSleepMax makes the next nap's length fixed).
//
// Timers are set to end between two frames (e.g. 0.505 s, not 0.5 s): the JavaScript
// version's step comes from differences of timestamps and is 1/60 s only up to the last
// bits, so a timer that ends exactly on a frame could run out a frame earlier or later.
import { mkdirSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import path from "node:path";
import { launchBrowser } from "./browser.mjs";
import { GameDriver, parseVersionArgs, serveGame } from "./game-driver.mjs";

// ---- What counts as the same ------------------------------------------------------------

// The Rust version need not be an exact replica: the check compares gameplay, what a player
// would notice. States, outcomes and the order of what happens must match; numbers may differ
// within generous tolerances, and a state may change a few frames earlier or later.
//
// Where the numbers come from: positions and timers follow the same arithmetic in both
// versions and differ only in the last bits (the JavaScript version gets its step from
// timestamp differences, the Rust version uses exactly 1/60 s; neither's state depends on
// Math.sin). The paint layers are blended differently: Chromium's canvas stores colours
// premultiplied with 8-bit approximations, the Rust version blends straight colours and rounds
// exactly. Repeated coats saturate at an opacity of 249 of 255 in the JavaScript version and
// 252 in the Rust version, and the canvas' colours drift a few levels from the paint's. So the
// paint on the brush (it only drains while a stroke changes pixels) and the coverage differ a
// little, and with them when the brush needs refilling and when the wall is finished.

// Largest allowed difference of numbers, by field.
const TOLERANCES = {
  "player.x": 5, // view units: a little more than a frame of walking
  "player.climbHeight": 5,
  "ladder.x": 5,
  "cat.x": 5,
  "player.holdingCatFor": 0.1, // seconds
  "cat.sleepTimer": 0.1,
  "game.elapsed": 0.1,
  "bucket.angle": 0.1, // radians
  "bucket.spill": 0.1, // of 1
  "player.paint": 5, // of 100
  "game.paintedPercent": 3, // percentage points
  "coverage.meanAlpha": 3,
  "coverage.opaquePercent": 3,
  "coverage.meanColour": 10 // per channel, of 255
};
// Anything else (states, facing, outcome, input…) must be equal, but may change up to this
// many frames earlier or later in one version than in the other.
const FRAME_SLACK = 6;
// What happens, in order: every change of these must be the same in both versions.
const EVENT_FIELDS = ["player.state", "cat.state", "bucket.knockedOver", "game.outcome"];
// The coverage of the paint layer is measured every this many frames (and on the last one).
const COVERAGE_EVERY = 15;

// ---- The scenarios --------------------------------------------------------------------

// Every scenario is the body of a generator that runs in the page; every `yield` is one
// frame. Available: `state()`, `press(held)`, `set(patch)`, `hold(held, frames)`,
// `until(held, done, maxFrames)`, `walkTo(x, extra)`, `climbToTop()`, `climbDown()`,
// `setup(patch)` (the cat asleep for good, unless `patch` says otherwise) and `__game`.
const SCENARIOS = {
  "bottom-strip": `
    // Painting along the floor, with a single coat and then a thicker one at the ends.
    setup();
    __game.selectPaint("blue");
    yield* walkTo(75);
    yield* hold(["action"], 20);
    yield* until(["action", "right"], (s) => s.player.x >= 725);
    yield* hold(["action"], 20);
    yield* until(["action", "left"], (s) => s.player.x <= 75);
    yield* hold([], 10);
  `,

  "ladder": `
    // Grabbing the ladder needs a fresh press of the action; then carry it both ways.
    setup();
    yield* until(["action", "right"], (s) => s.player.x >= ladderCentre(s));
    yield* hold(["action"], 10); // still held from walking: no grab
    yield* hold([], 1);
    yield* hold(["action"], 5); // grab
    yield* hold(["action", "right"], 120); // to the right end of the wall
    yield* hold(["action", "left"], 60);
    yield* hold([], 10); // let go
    yield* hold(["right"], 20);
    yield* walkTo(ladderCentre(state()));
    yield* hold(["action"], 3);
    yield* hold(["action", "left"], 200); // to the left end of the wall
    yield* hold([], 10);
  `,

  "climbing": `
    // Up the ladder on the right, painting, over to the left and down again.
    setup();
    __game.selectPaint("green");
    yield* walkTo(ladderCentre(state()));
    yield* until(["up"], (s) => s.player.state === "climbing");
    yield* hold(["up"], 10);
    yield* until(["right"], (s) => s.player.x >= s.ladder.x + s.ladder.width + 3.5);
    yield* hold(["right"], 5); // against the side
    yield* until(["action", "up"], (s) => s.player.climbHeight >= s.ladder.height - 5);
    yield* hold(["action", "up"], 10); // against the top
    yield* hold(["action"], 18);
    yield* until(["action", "left"], (s) => s.player.x <= s.ladder.x - 3.5);
    yield* until(["action", "down"], (s) => s.player.climbHeight <= 0);
    yield* until(["down"], (s) => s.player.state === "walking");
    yield* hold(["left"], 20);
  `,

  "refilling": `
    // Painting until the brush is dry, then refilling it at the bucket.
    setup({ player: { paint: 6 } });
    __game.selectPaint("orange");
    yield* walkTo(80);
    yield* until(["action", "right"], (s) => s.player.paint <= 0, 600);
    yield* hold(["action", "right"], 20); // a dry brush paints nothing
    yield* walkTo(state().bucket.x);
    yield* until([], (s) => s.player.paint >= __game.MAX_PAINT);
    yield* hold([], 10);
  `,

  "repainting": `
    // Passes along the same stretch of floor: once the paint there is as thick as it gets,
    // does another pass still use up paint?
    setup();
    __game.selectPaint("blue");
    for (let pass = 0; pass < 12; pass++) {
      yield* walkTo(100);
      yield* until(["action", "right"], (s) => s.player.x >= 300);
    }
    yield* hold([], 10);
  `,

  "cat-to-bed": `
    // The cat wakes up, is caught, carried to bed, wakes up again and is caught again.
    setup({ cat: { sleepTimer: 0.505 }, config: { catSleepMin: 3.005, catSleepMax: 3.005 } });
    for (let nap = 0; nap < 2; nap++) {
      yield* until([], (s) => s.cat.state === "walking", 400);
      yield* until(() => [toward(state().cat.x)], (s) => s.cat.state === "carried", 400);
      yield* until(() => [toward(state().bed.x)], (s) => s.cat.state === "sleeping", 400);
      yield* walkTo(150);
    }
    yield* hold([], 30);
  `,

  "petting": `
    // Holding the cat for 30 s, Anubis sits down to pet it; moving makes him stand up again.
    setup({ cat: { sleepTimer: 0.205 }, config: { catSleepMin: 4.005, catSleepMax: 4.005, petCatAfter: 30.005 } });
    yield* until([], (s) => s.cat.state === "walking", 400);
    yield* until(() => [toward(state().cat.x)], (s) => s.cat.state === "carried", 400);
    yield* walkTo(350);
    yield* until([], (s) => s.player.state === "petting-cat", 60 * 32);
    yield* hold([], 60);
    yield* hold(["left"], 30); // stands up, holding the cat
    yield* hold([], 30);
    yield* until(() => [toward(state().bed.x)], (s) => s.cat.state === "sleeping", 400);
    yield* hold([], 30);
  `,

  "bucket": `
    // Up on the ladder, Anubis cannot catch the cat, and it knocks over the bucket.
    setup({ cat: { sleepTimer: 0.105 } });
    yield* walkTo(ladderCentre(state()));
    yield* until(["up"], (s) => s.player.state === "climbing");
    yield* hold(["up"], 30);
    yield* until([], (s) => s.game.over, 600);
    yield* hold(["left", "action"], 90); // the bucket falls over and spills; nothing moves any more
  `,

  "nightfall": `
    // The day ends while Anubis paints.
    setup();
    __game.set({ elapsed: state().config.dayLength - 3.005 });
    yield* until(["action", "right"], (s) => s.game.over, 400);
    yield* hold(["action", "left"], 60);
  `,

  "won-with-huge-brush": `
    // With a brush larger than the wall, standing still and painting wins.
    setup({ config: { brushRadius: 2000 } });
    __game.selectPaint("purple");
    yield* until(["action"], (s) => s.game.over, 300);
    yield* hold([], 30);
  `,

  "won-by-many-strokes": `
    // A whole game like the playtest's player: the bottom strip, then column after column.
    // Unlike the playtest's player, it refills before every stroke and for a fixed time, as the
    // paint on the brush may differ a little between the versions.
    setup();
    __game.selectPaint("trans-flag");
    const { WALL } = __game;
    function* refill() {
      yield* walkTo(state().bucket.x);
      yield* hold([], 25); // 25 frames of 5 paint each fill even a dry brush
    }
    function* paintBottomStrip() {
      yield* refill();
      yield* walkTo(WALL.x + 15);
      yield* hold(["action"], 18);
      yield* until(["action", "right"], (s) => s.player.x >= WALL.x + WALL.width - 15);
      yield* hold(["action"], 18);
    }
    function* moveLadderTo(x) {
      yield* walkTo(ladderCentre(state()));
      yield* hold([], 1);
      yield* until(["action"], (s) => s.player.state === "moving-ladder");
      // The ladder moves by 2.75 px per frame from 400, the columns are 40 px apart from 102:
      // a distance of 1.4 is never met exactly, where rounding could decide differently.
      yield* until((s) => ["action", s.ladder.x < x ? "right" : "left"], (s) => Math.abs(s.ladder.x - x) < 1.4);
      yield* hold([], 1);
    }
    function* paintColumn(x) {
      yield* refill();
      if (Math.abs(state().ladder.x - x) >= 2) yield* moveLadderTo(x);
      yield* walkTo(ladderCentre(state()));
      yield* until(["up"], (s) => s.player.state === "climbing");
      yield* until(["right"], (s) => s.player.x >= s.ladder.x + s.ladder.width + 3.5);
      yield* climbToTop(["action"]);
      yield* hold(["action"], 18);
      yield* until(["action", "left"], (s) => s.player.x <= s.ladder.x - 3.5);
      yield* climbDown(["action"]);
    }
    yield* paintBottomStrip();
    const first = WALL.x + 42;
    const last = WALL.x + WALL.width - 78;
    const count = Math.ceil((last - first) / 43) + 1;
    for (let i = 0; i < count && !state().game.over; i++) {
      yield* paintColumn(first + ((last - first) * i) / (count - 1));
    }
    if (!state().game.over) yield* paintBottomStrip();
    yield* until([], (s) => s.game.over, 10);
    yield* hold([], 30);
  `,

  "paint-switching": `
    // Every paint in turn, by selecting and by cycling both ways, on the ground and up the ladder.
    setup({ config: { paintDrainRate: 0 } });
    __game.selectPaint("red");
    yield* walkTo(80);
    for (let i = 0; i < 10; i++) {
      __game.cyclePaint(1);
      yield* hold(["action", "right"], 12);
    }
    __game.cyclePaint(-1);
    __game.cyclePaint(-1);
    yield* hold(["action", "right"], 12);
    __game.selectPaint("custom");
    yield* hold(["action", "right"], 12);
    __game.selectPaint("trans-flag"); // the flag's stripes, from the floor to the top of the ladder
    yield* walkTo(ladderCentre(state()));
    yield* until(["up"], (s) => s.player.state === "climbing");
    yield* until(["left"], (s) => s.player.x <= s.ladder.x - 3.5);
    yield* climbToTop(["action"]);
    __game.selectPaint("yellow");
    yield* climbDown(["action", "right"]);
    yield* hold([], 10);
  `
};

// The helpers of the scenarios, and the loop that records what happens on every frame.
const scenarioScript = (body, maxFrames) => `(() => {
  const state = () => __game.state();
  let held = [];
  const press = (keys) => {
    held = [...keys].sort();
    __game.press(held);
  };
  const set = (patch) => __game.set(patch);
  // The cat sleeps until told otherwise; its next naps last catSleepMin = catSleepMax.
  const setup = (patch = {}) => {
    set({ ...patch, cat: { sleepTimer: Infinity, ...patch.cat }, config: { catSleepMin: 8, catSleepMax: 8, ...patch.config } });
    __game.selectPaint("trans-flag");
    press([]);
  };
  function* hold(keys, frames) {
    for (let i = 0; i < frames; i++) {
      press(keys);
      yield;
    }
  }
  // Holds keys until done() or the end of the game.
  function* until(keys, done, maxFrames = 900) {
    for (let i = 0; !done(state()) && !state().game.over; i++) {
      if (i >= maxFrames) throw new Error("scenario step timed out: " + done);
      press(typeof keys === "function" ? keys(state()) : keys);
      yield;
    }
  }
  const toward = (x) => (state().player.x < x ? "right" : "left");
  const ladderCentre = (s) => s.ladder.x + s.ladder.width / 2;
  function* walkTo(x, extra = []) {
    yield* until(() => [toward(x), ...extra], (s) => Math.abs(s.player.x - x) < 4);
  }
  function* climbToTop(extra = []) {
    yield* until([...extra, "up"], (s) => s.player.climbHeight >= s.ladder.height - 5);
  }
  function* climbDown(extra = []) {
    yield* until([...extra, "down"], (s) => s.player.climbHeight <= 0);
    yield* until(["down"], (s) => s.player.state === "walking");
  }

  // Numbers that JSON cannot carry (an endless nap) become strings.
  const plain = (value) => (typeof value === "number" && !Number.isFinite(value) ? String(value) : value);
  const snapshot = (frame, withCoverage) => {
    const s = state();
    const record = {
      frame,
      input: held.join("+"),
      "player.x": s.player.x,
      "player.climbHeight": s.player.climbHeight,
      "player.state": s.player.state,
      "player.facing": s.player.facing,
      "player.facingWall": s.player.facingWall,
      "player.paint": s.player.paint,
      "player.holdingCatFor": s.player.holdingCatFor,
      "ladder.x": s.ladder.x,
      "cat.x": s.cat.x,
      "cat.state": s.cat.state,
      "cat.facing": s.cat.facing,
      "cat.sleepTimer": plain(s.cat.sleepTimer),
      "bucket.knockedOver": s.bucket.knockedOver,
      "bucket.angle": s.bucket.angle,
      "bucket.spill": s.bucket.spill,
      "game.over": s.game.over,
      "game.outcome": s.game.outcome,
      "game.elapsed": s.game.elapsed,
      "game.paintedPercent": s.game.paintedPercent,
      "paint.id": s.paint.id
    };
    if (withCoverage) {
      const coverage = __game.coverage();
      record["coverage.meanAlpha"] = coverage.meanAlpha;
      record["coverage.opaquePercent"] = coverage.opaquePercent;
      record["coverage.meanColour"] = coverage.meanColour;
    }
    return record;
  };

  const script = (function* () {
    ${body}
  })();
  // A script that fails still returns its trace so far, to find where the versions parted.
  const trace = [];
  try {
    for (let frame = 0; frame < ${maxFrames}; frame++) {
      if (script.next().done) {
        // Nothing changed since the last frame: measure its coverage too.
        if (trace.length) trace[trace.length - 1] = snapshot(frame - 1, true);
        return { trace };
      }
      __game.step(1);
      trace.push(snapshot(frame, frame % ${COVERAGE_EVERY} === 0));
    }
    return { trace, error: "the scenario did not end within ${maxFrames} frames" };
  } catch (error) {
    return { trace, error: error.message };
  }
})()`;

// ---- Running and comparing ------------------------------------------------------------

const MAX_FRAMES = 60 * 60 * 6;

// Plays a scenario on one version in its own Chromium: `{ trace, error }`, the state of every frame.
const play = async (version, url, body) => {
  const browser = await launchBrowser();
  try {
    const game = await GameDriver.open(browser, version, url);
    const run = await game.evaluate(scenarioScript(body, MAX_FRAMES));
    if (browser.errors.length) run.error ??= browser.errors.join("\n");
    return run;
  } finally {
    await browser.close();
  }
};

// Whether two values of a field count as the same; arrays (colours) element by element.
const same = (field, a, b) => {
  if (Array.isArray(a) && Array.isArray(b)) return a.length === b.length && a.every((x, i) => same(field, x, b[i]));
  if (typeof a === "number" && typeof b === "number" && field in TOLERANCES) {
    return Math.abs(a - b) <= TOLERANCES[field];
  }
  return a === b;
};

// Whether `value` of `field` is in the other trace within FRAME_SLACK frames of `frame`.
const nearby = (field, value, trace, frame) => {
  for (let i = Math.max(0, frame - FRAME_SLACK); i <= Math.min(trace.length - 1, frame + FRAME_SLACK); i++) {
    if (field in trace[i] && same(field, value, trace[i][field])) return true;
  }
  return false;
};

// The fields of frame `i` that differ, as `[field, js, rust]`. Numbers are compared on the same
// frame, everything else may be a few frames early or late.
const differences = (jsTrace, rustTrace, i) => {
  const [js, rust] = [jsTrace[i], rustTrace[i]];
  return Object.keys(js)
    .filter((field) => field !== "frame" && field in rust)
    .filter((field) =>
      field in TOLERANCES
        ? !same(field, js[field], rust[field])
        : !nearby(field, js[field], rustTrace, i) || !nearby(field, rust[field], jsTrace, i)
    )
    .map((field) => [field, js[field], rust[field]]);
};

// What happens in a trace, in order: "player.state: walking → climbing (frame 120)", ….
const events = (trace) => {
  const happened = [];
  trace.forEach((record, i) => {
    for (const field of EVENT_FIELDS) {
      const before = i ? trace[i - 1][field] : undefined;
      if (record[field] !== before) happened.push({ text: `${field}: ${before ?? "start"} → ${record[field]}`, frame: i });
    }
  });
  return happened;
};

// The first event that differs between the versions, if any.
const firstDifferentEvent = (jsTrace, rustTrace) => {
  const [jsEvents, rustEvents] = [events(jsTrace), events(rustTrace)];
  for (let i = 0; i < Math.max(jsEvents.length, rustEvents.length); i++) {
    if (jsEvents[i]?.text !== rustEvents[i]?.text) return { js: jsEvents[i], rust: rustEvents[i] };
  }
  return null;
};

// Largest difference of each toleranced field over the whole trace, for the summary.
const largestDifferences = (jsTrace, rustTrace) => {
  const largest = {};
  jsTrace.forEach((js, i) => {
    for (const field of Object.keys(TOLERANCES)) {
      const [a, b] = [js[field], rustTrace[i]?.[field]];
      if (typeof a === "number" && typeof b === "number") largest[field] = Math.max(largest[field] ?? 0, Math.abs(a - b));
    }
  });
  return largest;
};

const compare = (name, js, rust) => {
  const [jsTrace, rustTrace] = [js.trace, rust.trace];
  const failure = { name, ok: false, errors: { js: js.error, rust: rust.error } };
  const event = firstDifferentEvent(jsTrace, rustTrace);
  const frames = Math.min(jsTrace.length, rustTrace.length);
  for (let i = 0; i < frames; i++) {
    const differing = differences(jsTrace, rustTrace, i);
    if (differing.length) return { ...failure, frame: i, differing, js: jsTrace[i], event };
  }
  if (event || Math.abs(jsTrace.length - rustTrace.length) > FRAME_SLACK || js.error || rust.error) {
    return { ...failure, frame: frames, lengths: [jsTrace.length, rustTrace.length], event };
  }
  const outcome = jsTrace.at(-1)["game.outcome"];
  return { name, ok: true, frames, outcome, events: events(jsTrace).length, largest: largestDifferences(jsTrace, rustTrace) };
};

const format = (value) => (typeof value === "number" ? String(Number(value.toPrecision(6))) : JSON.stringify(value));
const seconds = (frame) => `${(frame / 60).toFixed(2)} s`;
const describeEvent = (event) => (event ? `${event.text} in frame ${event.frame} (${seconds(event.frame)})` : "nothing");

const report = (result) => {
  if (result.ok) {
    const notable = ["player.x", "player.paint", "game.paintedPercent", "coverage.meanAlpha"]
      .filter((field) => field in result.largest)
      .map((field) => `${field} ${format(result.largest[field])}`)
      .join(", ");
    console.log(
      `ok    ${result.name}: ${result.frames} frames, ${result.events} events, outcome ${result.outcome ?? "none"}; ` +
        `largest differences: ${notable}`
    );
    return;
  }
  console.log(`FAIL  ${result.name}: first difference in frame ${result.frame} (${seconds(result.frame)})`);
  if (result.differing) {
    console.log(`  input on JavaScript: ${result.js.input || "none"}`);
    for (const [field, js, rust] of result.differing) {
      console.log(`  ${field}: JavaScript ${format(js)}, Rust ${format(rust)}`);
    }
  } else if (result.lengths[0] !== result.lengths[1]) {
    console.log(`  the scenario ran for ${result.lengths[0]} frames on JavaScript, ${result.lengths[1]} on Rust`);
  }
  if (result.event) {
    console.log(`  first different event: JavaScript ${describeEvent(result.event.js)}; Rust ${describeEvent(result.event.rust)}`);
  }
  if (result.errors.js) console.log(`  the script failed on JavaScript: ${result.errors.js}`);
  if (result.errors.rust) console.log(`  the script failed on Rust: ${result.errors.rust}`);
};

// Runs `tasks` (functions returning promises) with at most `limit` at once.
const inParallel = async (tasks, limit) => {
  const results = [];
  let next = 0;
  const worker = async () => {
    while (next < tasks.length) {
      const index = next++;
      results[index] = await tasks[index]();
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, tasks.length) }, worker));
  return results;
};

const { rustSite, rest: args } = parseVersionArgs(process.argv.slice(2));
const dumpIndex = args.indexOf("--dump");
const dumpDir = dumpIndex >= 0 ? path.resolve(args.splice(dumpIndex, 2)[1]) : null;
const names = args;
const unknown = names.filter((name) => !(name in SCENARIOS));
if (unknown.length) {
  console.error(`unknown scenarios: ${unknown.join(", ")}; known: ${Object.keys(SCENARIOS).join(", ")}`);
  process.exit(2);
}
const chosen = names.length ? names : Object.keys(SCENARIOS);

const jsSite = await serveGame("js");
const rustServer = await serveGame("rust", { rustSite });
let results;
try {
  // Every scenario on both versions at once, a few scenarios at a time.
  const tasks = chosen.map((name) => async () => {
    const [js, rust] = await Promise.all([
      play("js", jsSite.url, SCENARIOS[name]),
      play("rust", rustServer.url, SCENARIOS[name])
    ]);
    if (dumpDir) {
      mkdirSync(dumpDir, { recursive: true });
      writeFileSync(path.join(dumpDir, `${name}.js.json`), JSON.stringify(js));
      writeFileSync(path.join(dumpDir, `${name}.rust.json`), JSON.stringify(rust));
    }
    const result = compare(name, js, rust);
    report(result);
    return result;
  });
  results = await inParallel(tasks, Math.max(2, Math.floor(availableParallelism() / 2)));
} finally {
  await rustServer.close();
  await jsSite.close();
}

const failed = results.filter((result) => !result.ok);
if (failed.length) {
  console.error(`The versions differ in ${failed.length} of ${results.length} scenarios: ${failed.map((r) => r.name).join(", ")}.`);
  process.exit(1);
}
console.log(`Both versions agree on all ${results.length} scenarios.`);
