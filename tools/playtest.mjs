#!/usr/bin/env node
// Measures how long a competent player needs to paint the whole wall, to tune
// the length of the day (CFG.dayLength). An automated player plays the real
// game in headless Chromium, with real coverage, for several random seeds (the
// cat's sleep times are random). The day is made endless for this.
//
//   node tools/playtest.mjs [runs]          measure, with an endless day
//   node tools/playtest.mjs [runs] --check  fail unless every run wins before nightfall
//
// Either version of the game: `--version js` (the default) or `--version rust`
// (the site from `nix build .#wasm`, or `--rust-site DIR`); see tools/game-driver.mjs.
//
// Strategy of the automated player:
//   1. paint the bottom strip while walking along the wall (and again at the end,
//      where the ladder stood the first time),
//   2. move the ladder across the wall in steps of about 43 px, the largest step
//      that still paints the strip hidden behind the ladder from the next spot,
//      and at each spot paint a column up on the right and down on the left,
//   3. refill the brush before every column,
//   4. whenever the cat wakes up: drop everything, catch it, carry it to bed.
import { launchBrowser } from "./browser.mjs";
import { GameDriver, parseVersionArgs, serveGame } from "./game-driver.mjs";

const { version, rustSite, rest: args } = parseVersionArgs(process.argv.slice(2));
const check = args.includes("--check");
const runs = Number(args.find((arg) => /^\d+$/.test(arg)) ?? 5);

// Runs in the page, on the driver (`__game`); every yield is one frame.
const PLAYER = `
window.__player = (function* () {
  const { WALL, MAX_PAINT } = __game;
  if (!__check) __game.set({ config: { dayLength: Infinity } });
  const state = () => __game.state();
  const press = (held) => __game.press(held);
  class CatAwake extends Error {}

  // Holds keys until done(); gives up when the cat wakes, unless told otherwise.
  function* until(held, done, interruptible = true) {
    for (let frame = 0; !done(state()); frame++) {
      if (interruptible && state().cat.state !== "sleeping") throw new CatAwake();
      if (frame > 60 * 60) throw new Error("stuck: " + done + " " + JSON.stringify(state()));
      press(typeof held === "function" ? held(state()) : held);
      yield;
    }
  }
  const toward = (x) => (state().player.x < x ? "right" : "left");
  function* walkTo(x, extra = [], interruptible = true) {
    yield* until(() => [toward(x), ...extra], (s) => Math.abs(s.player.x - x) < 4, interruptible);
  }

  function* handleCat() {
    press([]);
    yield;
    // Climbing down next to a passing cat picks it up straight away.
    if (state().player.state === "climbing") {
      yield* until(["down"], (s) => s.player.state !== "climbing", false);
    }
    yield* until(() => [toward(state().cat.x)], (s) => s.cat.state === "carried", false);
    yield* until(() => [toward(state().bed.x)], (s) => s.cat.state === "sleeping", false);
  }
  // Retries a task from the start after dealing with the cat.
  function* task(steps) {
    for (;;) {
      try {
        return yield* steps();
      } catch (error) {
        if (!(error instanceof CatAwake)) throw error;
        yield* handleCat();
      }
    }
  }

  function* refill() {
    yield* walkTo(state().bucket.x);
    yield* until([], (s) => s.player.paint >= MAX_PAINT);
  }

  function* hold(held, seconds) {
    for (let i = 0; i < seconds * 60; i++) {
      if (state().cat.state !== "sleeping") throw new CatAwake();
      press(held);
      yield;
    }
  }

  // Along the floor; a single quick pass leaves a thin coat, so pause at the ends.
  function* paintBottomStrip(from = WALL.x + 15, to = WALL.x + WALL.width - 15) {
    if (state().player.paint < 90) yield* refill();
    yield* walkTo(from);
    yield* hold(["action"], 0.3);
    yield* until(["action", "right"], (s) => s.player.x >= to);
    yield* hold(["action"], 0.3);
  }

  const ladderCentre = (s) => s.ladder.x + s.ladder.width / 2;

  function* moveLadderTo(x) {
    if (Math.abs(state().ladder.x - x) < 2) return;
    yield* walkTo(ladderCentre(state()));
    press([]);
    yield;
    yield* until(["action"], (s) => s.player.state === "moving-ladder");
    yield* until((s) => ["action", s.ladder.x < x ? "right" : "left"], (s) => Math.abs(s.ladder.x - x) < 2);
    press([]);
    yield;
  }

  function* paintColumn(x) {
    if (state().player.paint < 90) yield* refill();
    yield* moveLadderTo(x);
    yield* walkTo(ladderCentre(state()));
    yield* until(["up"], (s) => s.player.state === "climbing");
    yield* until(["right"], (s) => s.player.x >= s.ladder.x + s.ladder.width + 3.5);
    yield* until(["action", "up"], (s) => s.player.climbHeight >= s.ladder.height - 5);
    yield* hold(["action"], 0.3); // give the top edge a full coat
    yield* until(["action", "left"], (s) => s.player.x <= s.ladder.x - 3.5);
    yield* until(["action", "down"], (s) => s.player.climbHeight <= 0);
    yield* until(["down"], (s) => s.player.state === "walking");
  }

  yield* task(paintBottomStrip);
  const first = WALL.x + 42;
  const last = WALL.x + WALL.width - 78;
  const count = Math.ceil((last - first) / 43) + 1;
  for (let i = 0; i < count; i++) {
    const x = first + ((last - first) * i) / (count - 1);
    yield* task(() => paintColumn(x));
  }
  // Once more along the floor: where the ladder stood, and to thicken thin coats.
  yield* task(paintBottomStrip);
  press([]);
})();
window.__play = (maxFrames) => {
  for (let frame = 0; frame < maxFrames && !__game.state().game.over; frame++) {
    if (__player.next().done) break;
    __game.step(1);
  }
  const { game } = __game.state();
  return { elapsed: game.elapsed, painted: game.paintedPercent, outcome: game.outcome, gaps: __game.unpaintedAreas() };
};
`;

// Every run gets its own Chromium, and all runs play at the same time.
const playOnce = async (run, url) => {
  const browser = await launchBrowser({ seed: 1000 + run * 7919 });
  try {
    const game = await GameDriver.open(browser, version, url);
    await game.evaluate(`window.__check = ${check};`);
    await game.evaluate(PLAYER);
    const result = await game.evaluate("__play(60 * 60 * 20)");
    if (browser.errors.length) throw new Error(browser.errors.join("\n"));
    return result;
  } finally {
    await browser.close();
  }
};

const site = await serveGame(version, { rustSite });
let results;
try {
  results = await Promise.all(Array.from({ length: runs }, (_, i) => playOnce(i + 1, site.url)));
} finally {
  await site.close();
}
console.log(`The ${version === "js" ? "JavaScript" : "Rust"} version:`);
results.forEach((result, i) => {
  console.log(`run ${i + 1}: ${result.outcome ?? "unfinished"} after ${result.elapsed.toFixed(1)} s, ${result.painted}% painted`);
  if (result.outcome !== "won") console.log(`  unpainted areas (x,y:samples): ${result.gaps.join(" ")}`);
});

const times = results.filter((r) => r.outcome === "won").map((r) => r.elapsed).sort((a, b) => a - b);
if (times.length) {
  const median = times[Math.floor(times.length / 2)];
  console.log(`finished ${times.length}/${runs}; fastest ${times[0].toFixed(1)} s, median ${median.toFixed(1)} s, slowest ${times.at(-1).toFixed(1)} s`);
}
if (check && times.length < runs) {
  console.error("The automated player did not finish every game before nightfall: the game got too hard.");
  process.exit(1);
}
