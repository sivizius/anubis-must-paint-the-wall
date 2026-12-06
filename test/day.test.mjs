import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createGame } from "./harness.mjs";

const keepCatAsleep = (g) => g.eval("cat.sleepTimer = Infinity");

describe("the day", () => {
  it("starts before sunrise", () => {
    const g = createGame();
    g.step();
    assert.ok(g.eval("dayProgress()") < g.eval("SUN.rise"));
    assert.equal(g.eval("sunPosition(dayProgress())"), null);
  });

  it("ends the game when the night is complete", () => {
    const g = createGame();
    keepCatAsleep(g);
    g.eval("game.elapsed = CFG.dayLength - 0.5");
    g.step(g.seconds(0.4));
    assert.equal(g.eval("game.over"), false);
    g.step(g.seconds(0.2));
    assert.equal(g.eval("game.over"), true);
    assert.equal(g.eval("game.outcome"), "night");
    assert.equal(g.eval("endScreenText().title"), "NIGHT HAS FALLEN");
  });

  it("is won by painting the whole wall", () => {
    const g = createGame();
    // With the fake canvas, any paint counts as full coverage once nearly no coverage is required.
    g.eval("CFG.coverageTolerance = 0.999");
    g.keyDown("Space");
    g.step();
    assert.equal(g.eval("game.outcome"), "won");
    assert.equal(g.eval("endScreenText().title"), "WALL PAINTED!");
    const elapsed = g.eval("game.elapsed");
    g.step(10);
    assert.equal(g.eval("game.elapsed"), elapsed, "the clock stops");
  });

  it("still ends when the cat knocks over the bucket", () => {
    const g = createGame();
    g.eval("player.x = WALL.x + 15; cat.sleepTimer = 0");
    g.step(g.seconds(6));
    assert.equal(g.eval("game.outcome"), "bucket");
  });

  it("starts a new day on restart", () => {
    const g = createGame();
    keepCatAsleep(g);
    g.eval("game.elapsed = CFG.dayLength");
    g.step();
    g.keyDown("Space");
    g.step();
    assert.equal(g.eval("game.over"), false);
    assert.ok(g.eval("dayProgress()") < 0.01);
  });

  it("describes the time of day on the end screen", () => {
    const g = createGame();
    const phrase = (t) => g.eval(`timeOfDayPhrase(${t})`);
    assert.deepEqual(
      [0.05, 0.3, 0.5, 0.6, 0.75, 0.82].map(phrase),
      ["at dawn", "in the morning", "around noon", "in the afternoon", "at sunset", "at dusk"]
    );
  });

  it("gets light during the day and dark at night", () => {
    const g = createGame();
    const sky = (t) => g.json(`skyAt(${t})`);
    assert.ok(sky(0).light < 0.5 && sky(0).stars > 0.5, "night before dawn");
    assert.equal(sky(0.5).light, 1, "full daylight at noon");
    assert.equal(sky(0.5).stars, 0, "no stars at noon");
    assert.ok(sky(0.99).light < 0.3 && sky(0.99).stars > 0.9, "night at the end");
    assert.match(sky(0.3).top, /^#[0-9a-f]{6}$/);
  });
});

describe("sun and moon", () => {
  // Which windows (by index) show a point of the sky panorama.
  const windowsShowing = (g, point) =>
    g.json(`WINDOWS.map((win, i) => {
      const p = ${JSON.stringify(point)};
      const inside = p.x >= WALL.x + win.x && p.x <= WALL.x + win.x + win.width && p.y >= WALL.y + win.y && p.y <= HORIZON_Y;
      return inside ? i : -1;
    }).filter((i) => i >= 0)`);

  it("there is only one sun, seen through at most one window at a time", () => {
    const g = createGame();
    const seenIn = new Set();
    for (let t = 0; t <= 1; t += 0.002) {
      const sun = g.json(`sunPosition(${t})`);
      if (!sun) continue;
      const windows = windowsShowing(g, sun);
      assert.ok(windows.length <= 1, `sun in ${windows.length} windows at t=${t}`);
      for (const w of windows) seenIn.add(w);
    }
    assert.deepEqual([...seenIn].sort(), [0, 1], "it rises in the left window and sets in the right one");
  });

  it("rises in the east and sets in the west", () => {
    const g = createGame();
    const morning = g.json("sunPosition(0.2)");
    const evening = g.json("sunPosition(0.7)");
    assert.ok(morning.x < evening.x);
    assert.equal(g.json("sunPosition(0.85)"), null, "set after sunset");
  });

  it("shows the moon in the left window at the end of the night", () => {
    const g = createGame();
    assert.equal(g.json("moonPosition(0.5)"), null, "no moon during the day");
    assert.deepEqual(windowsShowing(g, g.json("moonPosition(0.99)")), [0]);
  });
});
