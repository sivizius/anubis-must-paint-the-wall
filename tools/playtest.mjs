#!/usr/bin/env node
// Measures how long a competent player needs to paint the whole wall, to tune
// the length of the day (CFG.dayLength). An automated player plays the real
// game in headless Chromium, with real canvas coverage, for several random
// seeds (the cat's sleep times are random). The day is made endless for this.
//
//   node tools/playtest.mjs [runs]          measure, with an endless day
//   node tools/playtest.mjs [runs] --check  fail unless every run wins before nightfall
//
// Strategy of the automated player:
//   1. paint the bottom strip while walking along the wall (and again at the end,
//      where the ladder stood the first time),
//   2. move the ladder across the wall in steps of about 43 px, the largest step
//      that still paints the strip hidden behind the ladder from the next spot,
//      and at each spot paint a column up on the right and down on the left,
//   3. refill the brush before every column,
//   4. whenever the cat wakes up: drop everything, catch it, carry it to bed.
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { launchBrowser } from "./browser.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const check = args.includes("--check");
const runs = Number(args.find((arg) => /^\d+$/.test(arg)) ?? 5);

const PLAYER = `
window.__player = (function* () {
  if (!__check) CFG.dayLength = Infinity;
  const CODES = ["Space", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];
  const press = (held) => CODES.forEach((code) => (keys[code] = held.includes(code)));
  class CatAwake extends Error {}

  // Holds keys until done(); gives up when the cat wakes, unless told otherwise.
  function* until(held, done, interruptible = true) {
    for (let frame = 0; !done(); frame++) {
      if (interruptible && cat.state !== "sleeping") throw new CatAwake();
      if (frame > 60 * 60) throw new Error("stuck: " + done + " " + JSON.stringify({ player, cat, ladder }));
      press(typeof held === "function" ? held() : held);
      yield;
    }
  }
  const toward = (x) => (player.x < x ? "ArrowRight" : "ArrowLeft");
  function* walkTo(x, extra = [], interruptible = true) {
    yield* until(() => [toward(x), ...extra], () => Math.abs(player.x - x) < 4, interruptible);
  }

  function* handleCat() {
    press([]);
    yield;
    // Climbing down next to a passing cat picks it up straight away.
    if (player.state === "climbing") yield* until(["ArrowDown"], () => player.state !== "climbing", false);
    yield* until(() => [toward(cat.x)], () => cat.state === "carried", false);
    yield* until(() => [toward(bed.x)], () => cat.state === "sleeping", false);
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
    yield* walkTo(bucket.x);
    yield* until([], () => player.paint >= MAX_PAINT);
  }

  function* hold(held, seconds) {
    for (let i = 0; i < seconds * 60; i++) {
      if (cat.state !== "sleeping") throw new CatAwake();
      press(held);
      yield;
    }
  }

  // Along the floor; a single quick pass leaves a thin coat, so pause at the ends.
  function* paintBottomStrip(from = WALL.x + 15, to = WALL.x + WALL.width - 15) {
    if (player.paint < 90) yield* refill();
    yield* walkTo(from);
    yield* hold(["Space"], 0.3);
    yield* until(["Space", "ArrowRight"], () => player.x >= to);
    yield* hold(["Space"], 0.3);
  }

  function* moveLadderTo(x) {
    if (Math.abs(ladder.x - x) < 2) return;
    yield* walkTo(ladder.x + ladder.width / 2);
    press([]);
    yield;
    yield* until(["Space"], () => player.state === "moving-ladder");
    yield* until(() => ["Space", ladder.x < x ? "ArrowRight" : "ArrowLeft"], () => Math.abs(ladder.x - x) < 2);
    press([]);
    yield;
  }

  function* paintColumn(x) {
    if (player.paint < 90) yield* refill();
    yield* moveLadderTo(x);
    yield* walkTo(ladder.x + ladder.width / 2);
    yield* until(["ArrowUp"], () => player.state === "climbing");
    yield* until(["ArrowRight"], () => player.x >= ladder.x + ladder.width + 3.5);
    yield* until(["Space", "ArrowUp"], () => player.climbHeight >= ladder.height - 5);
    yield* hold(["Space"], 0.3); // give the top edge a full coat
    yield* until(["Space", "ArrowLeft"], () => player.x <= ladder.x - 3.5);
    yield* until(["Space", "ArrowDown"], () => player.climbHeight <= 0);
    yield* until(["ArrowDown"], () => player.state === "walking");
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
  for (let frame = 0; frame < maxFrames && !game.over; frame++) {
    if (__player.next().done) break;
    __step(1);
  }
  return { elapsed: game.elapsed, painted: game.paintedPercent, outcome: game.outcome, gaps: unpaintedAreas() };
};

// Where paint is still missing: wall-local areas of 20 x 20 pixels with thin coverage.
window.unpaintedAreas = () => {
  const pixels = paintCtx.getImageData(0, 0, WALL.width, WALL.height).data;
  const areas = {};
  forEachPaintableSample((wx, wy) => {
    if (pixels[(wy * WALL.width + wx) * 4 + 3] >= 200) return;
    const key = Math.floor(wx / 20) * 20 + "," + Math.floor(wy / 20) * 20;
    areas[key] = (areas[key] ?? 0) + 1;
  });
  return Object.entries(areas).filter(([, n]) => n > 3).map(([area, n]) => area + ":" + n);
};
`;

// Every run gets its own Chromium, and all runs play at the same time.
const playOnce = async (run) => {
  const browser = await launchBrowser({ seed: 1000 + run * 7919 });
  try {
    await browser.open(pathToFileURL(path.join(root, "index.html")).href);
    await browser.evaluate(`window.__check = ${check};`);
    await browser.evaluate(PLAYER);
    const result = await browser.evaluate("__play(60 * 60 * 20)");
    if (browser.errors.length) throw new Error(browser.errors.join("\n"));
    return result;
  } finally {
    await browser.close();
  }
};

const results = await Promise.all(Array.from({ length: runs }, (_, i) => playOnce(i + 1)));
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
