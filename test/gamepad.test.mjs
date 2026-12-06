import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createGame, createGamepad } from "./harness.mjs";

const A = 0;
const LEFT_SHOULDER = 4;
const RIGHT_SHOULDER = 5;
const RIGHT_TRIGGER = 7;
const START = 9;
const DPAD_UP = 12;

const press = (pad, button, pressed = true) => {
  pad.buttons[button] = { pressed, value: pressed ? 1 : 0 };
};

const gameWithGamepad = () => {
  const pad = createGamepad();
  const g = createGame({ gamepads: [null, pad] }); // empty slots are normal
  g.eval("cat.sleepTimer = Infinity");
  return { g, pad };
};

describe("gamepad", () => {
  it("moves with the left stick, ignoring small movements", () => {
    const { g, pad } = gameWithGamepad();
    pad.axes[0] = 0.2;
    g.step(g.seconds(0.5));
    assert.equal(g.eval("player.x"), 150, "inside the dead zone");
    pad.axes[0] = 0.9;
    g.step(g.seconds(0.5));
    assert.ok(g.eval("player.x") > 150);
    assert.equal(g.eval("player.facing"), 1);
  });

  it("climbs with the d-pad", () => {
    const { g, pad } = gameWithGamepad();
    g.eval("player.x = ladder.x + ladder.width / 2");
    press(pad, DPAD_UP);
    g.step(g.seconds(0.5));
    assert.equal(g.eval("player.state"), "climbing");
    assert.ok(g.eval("player.climbHeight") > 0);
  });

  it("paints with A and with the right trigger", () => {
    for (const button of [A, RIGHT_TRIGGER]) {
      const { g, pad } = gameWithGamepad();
      press(pad, button);
      g.step();
      assert.ok(g.eval("player.paint") < 100, `button ${button}`);
    }
  });

  it("switches paints with the shoulder buttons, once per press", () => {
    const { g, pad } = gameWithGamepad();
    press(pad, RIGHT_SHOULDER);
    g.step(10);
    assert.equal(g.eval("paintSelection.id"), "blue");
    press(pad, RIGHT_SHOULDER, false);
    g.step();
    press(pad, LEFT_SHOULDER);
    g.step();
    assert.equal(g.eval("paintSelection.id"), "trans-flag");
  });

  it("restarts with A or Start after the game ends", () => {
    for (const button of [A, START]) {
      const { g, pad } = gameWithGamepad();
      g.eval("game.elapsed = CFG.dayLength");
      g.step();
      assert.equal(g.eval("game.over"), true);
      press(pad, button);
      g.step();
      assert.equal(g.eval("game.over"), false, `button ${button}`);
    }
  });

  it("keeps working when the Gamepad API is unavailable", () => {
    const g = createGame();
    g.eval("navigator.getGamepads = () => { throw new Error('blocked'); }");
    g.keyDown("ArrowRight");
    g.step(10);
    assert.ok(g.eval("player.x") > 150);
  });
});
