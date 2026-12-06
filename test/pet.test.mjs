import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createGame } from "./harness.mjs";

// A game in which Anubis has just picked up the cat, away from its bed.
const holdingTheCat = () => {
  const g = createGame();
  g.eval("player.x = 300; cat.sleepTimer = 0");
  for (let frame = 0; frame < g.seconds(10) && g.eval("cat.state") !== "carried"; frame++) g.step();
  assert.equal(g.eval("cat.state"), "carried");
  return g;
};

describe("petting the cat", () => {
  it("starts after holding the cat for 30 seconds", () => {
    const g = holdingTheCat();
    g.step(g.seconds(29));
    assert.equal(g.eval("player.state"), "carrying-cat");
    g.step(g.seconds(1.5));
    assert.equal(g.eval("player.state"), "petting-cat");
    assert.equal(g.eval("cat.state"), "carried");
  });

  it("waits until Anubis stands still", () => {
    const g = holdingTheCat();
    g.keyDown("ArrowLeft"); // walking towards the left wall and on along it
    g.step(g.seconds(31));
    assert.equal(g.eval("player.state"), "carrying-cat");
    g.keyUp("ArrowLeft");
    g.step();
    assert.equal(g.eval("player.state"), "petting-cat");
  });

  it("stands up and keeps the cat when told to move", () => {
    for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]) {
      const g = holdingTheCat();
      g.step(g.seconds(31));
      assert.equal(g.eval("player.state"), "petting-cat");
      g.keyDown(key);
      g.step();
      assert.equal(g.eval("player.state"), "carrying-cat", key);
      assert.equal(g.eval("cat.state"), "carried", key);
      g.keyUp(key);
      g.step(g.seconds(5));
      assert.equal(g.eval("player.state"), "carrying-cat", `${key}: the 30 seconds start again`);
    }
  });

  it("can still bring the cat to bed afterwards", () => {
    const g = holdingTheCat();
    g.step(g.seconds(31));
    g.keyDown("ArrowRight");
    g.step(g.seconds(3));
    assert.equal(g.eval("cat.state"), "sleeping");
    assert.equal(g.eval("player.state"), "walking");
  });

  it("does not stop the day", () => {
    const g = holdingTheCat();
    g.step(g.seconds(31));
    const before = g.eval("game.elapsed");
    g.step(g.seconds(2));
    assert.ok(g.eval("game.elapsed") > before + 1.9);
  });
});
