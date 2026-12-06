import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createGame } from "./harness.mjs";

// For tests that run long enough for the cat to wake up and interfere.
const keepCatAsleep = (g) => g.eval("cat.sleepTimer = Infinity");

describe("start of the game", () => {
  it("starts with a fresh state", () => {
    const g = createGame();
    g.step();
    assert.equal(g.eval("player.x"), 150);
    assert.equal(g.eval("player.state"), "walking");
    assert.equal(g.eval("player.paint"), 100);
    assert.equal(g.eval("cat.state"), "sleeping");
    assert.equal(g.eval("game.over"), false);
    assert.equal(g.eval("game.paintedPercent"), 0);
  });

  it("counts only coverage samples outside the windows", () => {
    const g = createGame();
    // 170 x 88 samples on the wall, minus 23 x 23 per window.
    assert.equal(g.eval("PAINTABLE_SAMPLE_COUNT"), 170 * 88 - 2 * 23 * 23);
  });
});

describe("formatTime", () => {
  it("formats minutes and seconds with one decimal", () => {
    const g = createGame();
    assert.equal(g.eval("formatTime(0)"), "00:00.0");
    assert.equal(g.eval("formatTime(5)"), "00:05.0");
    assert.equal(g.eval("formatTime(75.5)"), "01:15.5");
  });
});

describe("walking", () => {
  it("moves with the arrow keys and stays inside the wall", () => {
    const g = createGame();
    keepCatAsleep(g);
    g.keyDown("ArrowRight");
    g.step(g.seconds(0.5));
    assert.ok(g.eval("player.x") > 150);
    assert.equal(g.eval("player.facing"), 1);
    g.step(g.seconds(5));
    assert.equal(g.eval("player.x"), g.eval("WALL.x + WALL.width - 15"));
    g.keyUp("ArrowRight");
    g.keyDown("KeyA");
    g.step(g.seconds(6));
    assert.equal(g.eval("player.x"), g.eval("WALL.x + 15"));
    assert.equal(g.eval("player.facing"), -1);
  });
});

describe("painting", () => {
  it("uses up paint only when it changes the wall", () => {
    const g = createGame();
    g.keyDown("Space");
    g.step();
    const afterFirstStroke = g.eval("player.paint");
    assert.ok(afterFirstStroke < 100);
    assert.ok(g.eval("game.paintedPercent") > 0);
    g.step(10);
    assert.equal(g.eval("player.paint"), afterFirstStroke, "painting over fresh paint is free");
  });

  it("does not paint with an empty brush", () => {
    const g = createGame();
    g.eval("player.paint = 0");
    g.keyDown("Space");
    g.step(10);
    assert.equal(g.eval("game.paintedPercent"), 0);
  });

  it("refills the brush at the bucket", () => {
    const g = createGame();
    g.eval("player.paint = 10; player.x = bucket.x");
    g.step(g.seconds(0.5));
    assert.equal(g.eval("player.paint"), 100);
  });
});

describe("ladder", () => {
  const atLadder = (g) => g.eval("player.x = ladder.x + ladder.width / 2");

  it("can be grabbed and carried", () => {
    const g = createGame();
    atLadder(g);
    g.keyDown("Space");
    g.step();
    assert.equal(g.eval("player.state"), "moving-ladder");
    const ladderStart = g.eval("ladder.x");
    g.keyDown("ArrowRight");
    g.step(g.seconds(0.5));
    assert.ok(g.eval("ladder.x") > ladderStart);
    assert.equal(g.eval("player.x - ladder.x"), g.eval("ladder.width / 2"), "Anubis moves along with the ladder");
    g.keyUp("Space");
    g.step();
    assert.equal(g.eval("player.state"), "walking");
  });

  it("can be climbed up and down", () => {
    const g = createGame();
    keepCatAsleep(g);
    atLadder(g);
    g.keyDown("ArrowUp");
    g.step(g.seconds(0.5));
    assert.equal(g.eval("player.state"), "climbing");
    assert.ok(g.eval("player.climbHeight") > 0);
    g.step(g.seconds(5));
    assert.equal(g.eval("player.climbHeight"), g.eval("ladder.height - 5"), "stops at the top");
    g.keyUp("ArrowUp");
    g.keyDown("ArrowDown");
    g.step(g.seconds(5));
    assert.equal(g.eval("player.climbHeight"), 0);
    assert.equal(g.eval("player.state"), "walking");
  });
});

describe("cat", () => {
  it("knocks over the bucket when nobody stops it, ending the game", () => {
    const g = createGame();
    g.eval("player.x = WALL.x + 15; cat.sleepTimer = 0.1");
    g.step(g.seconds(0.2));
    assert.equal(g.eval("cat.state"), "walking");
    g.step(g.seconds(6));
    assert.equal(g.eval("game.over"), true);
    assert.equal(g.eval("bucket.knockedOver"), true);
    const time = g.eval("game.elapsed");
    g.step(10);
    assert.equal(g.eval("game.elapsed"), time, "the clock stops");
  });

  it("can be carried back to its bed", () => {
    const g = createGame();
    g.eval("player.x = 450; cat.sleepTimer = 0.1");
    g.step(g.seconds(2));
    assert.equal(g.eval("cat.state"), "carried");
    assert.equal(g.eval("player.state"), "carrying-cat");
    g.keyDown("ArrowRight");
    g.step(g.seconds(1));
    assert.equal(g.eval("cat.state"), "sleeping");
    assert.equal(g.eval("player.state"), "walking");
    assert.ok(g.eval("cat.sleepTimer") >= g.eval("CFG.catSleepMin"));
  });
});

describe("restarting", () => {
  const endGame = (g) => {
    g.eval("player.x = WALL.x + 15; cat.sleepTimer = 0");
    g.step(g.seconds(6));
    assert.equal(g.eval("game.over"), true);
  };

  it("restarts with Space", () => {
    const g = createGame();
    endGame(g);
    g.keyDown("Space");
    g.step();
    assert.equal(g.eval("game.over"), false);
    assert.equal(g.eval("bucket.knockedOver"), false);
    assert.equal(g.eval("cat.state"), "sleeping");
    assert.equal(g.eval("player.x"), 150);
  });

  it("restarts with the Try Again button", () => {
    const g = createGame();
    endGame(g);
    g.elements.game.dispatch("pointerdown", { clientX: 400, clientY: 297 });
    assert.equal(g.eval("game.over"), false);
  });
});

describe("touch controls", () => {
  it("moves with the d-pad", () => {
    const g = createGame();
    const dpad = g.elements.dpad;
    dpad.dispatch("pointerdown", { clientX: 120, clientY: 66 });
    assert.equal(g.eval("dpadDirections.right"), true);
    g.step(g.seconds(0.5));
    assert.ok(g.eval("player.x") > 150);
    dpad.dispatch("pointermove", { clientX: 66, clientY: 10 });
    assert.deepEqual(g.json("dpadDirections"), { left: false, right: false, up: true, down: false });
    dpad.dispatch("pointerup");
    assert.equal(g.eval("dpadDirections.up"), false);
  });

  it("supports diagonals on the d-pad", () => {
    const g = createGame();
    g.elements.dpad.dispatch("pointerdown", { clientX: 120, clientY: 10 });
    assert.deepEqual(g.json("dpadDirections"), { left: false, right: true, up: true, down: false });
  });

  it("paints with the touch button", () => {
    const g = createGame();
    const button = g.elements["btn-paint"];
    button.dispatch("pointerdown");
    assert.ok(button.classes.has("active"));
    g.step();
    assert.ok(g.eval("player.paint") < 100);
    button.dispatch("pointerup");
    assert.equal(g.eval("input.touchButtonDown"), false);
    assert.ok(!button.classes.has("active"));
  });

  it("only lets the finger that touched the canvas release it", () => {
    const g = createGame();
    const canvas = g.elements.game;
    canvas.dispatch("pointerdown", { pointerId: 1, clientX: 600, clientY: 300 });
    canvas.dispatch("pointerup", { pointerId: 2 });
    assert.equal(g.eval("pointer.down"), true);
    canvas.dispatch("pointerup", { pointerId: 1 });
    assert.equal(g.eval("pointer.down"), false);
  });

  it("releases every input when the page loses focus", () => {
    const g = createGame();
    g.keyDown("ArrowLeft");
    g.elements.dpad.dispatch("pointerdown", { clientX: 120, clientY: 66 });
    g.elements["btn-paint"].dispatch("pointerdown");
    g.fireWindow("blur", {});
    assert.equal(g.eval("keys.ArrowLeft"), false);
    assert.equal(g.eval("dpadDirections.right"), false);
    assert.equal(g.eval("input.touchButtonDown"), false);
  });
});
