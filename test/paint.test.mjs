import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createGame, createMemoryStorage } from "./harness.mjs";

const BLUE = "#5bcefa";
const PINK = "#f5a9b8";
const WHITE = "#ffffff";

// Centre of the n-th paint swatch in the HUD (view coordinates = client coordinates in the harness).
const swatchCenter = (n) => ({ clientX: 584 + n * 23 + 9, clientY: 20 });

// Paints for one frame and returns the fill styles that went onto the wall.
const paintOneFrame = (g) => {
  g.eval("paintCtx.fills.length = 0");
  g.keyDown("Space");
  g.step();
  g.keyUp("Space");
  return g.json("paintCtx.fills");
};

describe("trans pride flag paint", () => {
  it("is the default paint", () => {
    const g = createGame();
    assert.equal(g.eval("paintSelection.id"), "trans-flag");
  });

  it("has five horizontal stripes: blue, pink, white, pink, blue", () => {
    const g = createGame();
    const colorAt = (y) => g.eval(`paintColorAt(currentPaint(), ${y})`);
    assert.deepEqual([0, 100, 175, 250, 349].map(colorAt), [BLUE, PINK, WHITE, PINK, BLUE]);
  });

  it("paints each stripe in its own colour", () => {
    const g = createGame();
    // On the ground the stroke reaches from the lower pink stripe down to the floor.
    const fills = paintOneFrame(g);
    assert.ok(fills.includes(PINK), "lower pink stripe");
    assert.ok(fills.includes(BLUE), "bottom blue stripe");
    assert.ok(!fills.includes(WHITE), "nothing outside the stroke");
  });

  it("switches the brush colour by itself while climbing", () => {
    const g = createGame();
    g.eval("cat.sleepTimer = Infinity; player.x = ladder.x + ladder.width / 2");
    g.keyDown("ArrowUp");
    g.step(g.seconds(5));
    g.keyUp("ArrowUp");
    assert.equal(g.eval("brushColor()"), BLUE, "top stripe");
    assert.deepEqual(paintOneFrame(g), [BLUE]);

    g.eval("player.climbHeight = 127"); // brush at the middle of the wall
    assert.equal(g.eval("brushColor()"), WHITE);
    assert.deepEqual(paintOneFrame(g), [WHITE]);
  });
});

describe("choosing a paint", () => {
  it("selects a colour by clicking its swatch, without painting", () => {
    const g = createGame();
    g.elements.game.dispatch("pointerdown", swatchCenter(2));
    assert.equal(g.eval("paintSelection.id"), "red");
    assert.equal(g.eval("pointer.down"), false);
    assert.deepEqual(paintOneFrame(g), ["#dc2626"]);
  });

  it("cycles through the paints with C and Shift+C", () => {
    const g = createGame();
    g.fireWindow("keydown", { code: "KeyC", preventDefault() {} });
    assert.equal(g.eval("paintSelection.id"), "blue");
    g.fireWindow("keydown", { code: "KeyC", shiftKey: true, preventDefault() {} });
    g.fireWindow("keydown", { code: "KeyC", shiftKey: true, preventDefault() {} });
    assert.equal(g.eval("paintSelection.id"), "custom", "wraps around");
  });

  it("ignores key repeat when cycling", () => {
    const g = createGame();
    g.fireWindow("keydown", { code: "KeyC", repeat: true, preventDefault() {} });
    assert.equal(g.eval("paintSelection.id"), "trans-flag");
  });

  it("uses a custom colour from the colour picker", () => {
    const g = createGame();
    const picker = g.elements["custom-color"];
    picker.value = "#123456";
    picker.dispatch("input");
    assert.equal(g.eval("paintSelection.id"), "custom");
    assert.deepEqual(paintOneFrame(g), ["#123456"]);

    picker.value = "not a colour";
    picker.dispatch("input");
    assert.equal(g.eval("CUSTOM_PAINT.color"), "#123456");
  });

  it("uses up paint when painting over a different colour, but not over the same one", () => {
    const g = createGame();
    paintOneFrame(g);
    g.eval("player.paint = 100");
    paintOneFrame(g);
    assert.equal(g.eval("player.paint"), 100, "same paint again is free");
    g.elements.game.dispatch("pointerdown", swatchCenter(5)); // green
    paintOneFrame(g);
    assert.ok(g.eval("player.paint") < 100, "repainting in green costs paint");
  });

  it("keeps the selected paint when restarting", () => {
    const g = createGame();
    g.elements.game.dispatch("pointerdown", swatchCenter(6));
    g.eval("resetGame()");
    assert.equal(g.eval("paintSelection.id"), "purple");
  });
});

describe("remembering the paint", () => {
  it("restores the selection and custom colour in the next game", () => {
    const storage = createMemoryStorage();
    const first = createGame({ storage });
    first.elements["custom-color"].value = "#abcdef";
    first.elements["custom-color"].dispatch("input");
    first.elements.game.dispatch("pointerdown", swatchCenter(6));

    const second = createGame({ storage });
    assert.equal(second.eval("paintSelection.id"), "purple");
    assert.equal(second.eval("CUSTOM_PAINT.color"), "#abcdef");
    assert.equal(second.elements["custom-color"].value, "#abcdef");
  });

  it("falls back to the trans pride flag on broken saved data", () => {
    const storage = createMemoryStorage();
    storage.setItem("anubis-must-paint-the-wall.paint", "{not json");
    assert.equal(createGame({ storage }).eval("paintSelection.id"), "trans-flag");
    storage.setItem("anubis-must-paint-the-wall.paint", JSON.stringify({ id: "plaid", customColor: "red" }));
    const g = createGame({ storage });
    assert.equal(g.eval("paintSelection.id"), "trans-flag");
    assert.equal(g.eval("CUSTOM_PAINT.color"), "#14b8a6");
  });
});
