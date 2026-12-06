#!/usr/bin/env node
// Records the scripted demo below in headless Chromium and writes
// dist/gameplay.gif, which the deployment publishes next to the game. Needs
// Chromium (CHROMIUM=...) and ImageMagick (MAGICK=...).
//
//   node tools/record-gameplay.mjs [output.gif]
//   node tools/record-gameplay.mjs --check   only check that the demo plays to its end (no drawing, no GIF)
//
// `--site DIR` records the game built there (default: what `make site` builds).
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { launchBrowser } from "./browser.mjs";
import { GameDriver, parseSiteArgs, root, serveGame } from "./game-driver.mjs";

const { site: siteDir, rest: allArgs } = parseSiteArgs(process.argv.slice(2));
const check = allArgs.includes("--check");
const args = allArgs.filter((arg) => arg !== "--check");
const output = path.resolve(args[0] ?? path.join(root, "dist", "gameplay.gif"));
mkdirSync(path.dirname(output), { recursive: true });
const magick = process.env.MAGICK || "magick";
const FPS = 15;
const FRAMES_PER_CAPTURE = 60 / FPS;

// The demo runs inside the page as a generator, on the driver (`__game`); every
// yield is one 60 fps frame.
const DEMO = `
window.__demo = (function* () {
  const state = () => __game.state();
  function* hold(held, seconds) { __game.press(held); for (let i = 0; i < seconds * 60; i++) yield; }
  function* until(held, done, maxFrames = 900) {
    __game.press(held);
    for (let i = 0; !done(state()); i++) {
      if (i >= maxFrames) throw new Error("demo step timed out: " + done);
      yield;
    }
  }
  const ladderCentre = (s) => s.ladder.x + s.ladder.width / 2;

  __game.selectPaint("trans-flag");
  // Late afternoon: the sun sets in the right window.
  __game.set({ elapsed: 0.66 * state().config.dayLength, cat: { sleepTimer: Infinity } });
  yield* hold([], 0.4);
  yield* until(["action", "right"], (s) => s.player.x >= 380);           // paint the bottom stripes
  yield* until(["right"], (s) => s.player.x >= ladderCentre(s));
  yield* until(["up"], (s) => s.player.state === "climbing");
  yield* until(["action", "up"], (s) => s.player.climbHeight >= s.ladder.height - 5);  // a full flag
  yield* hold(["action", "left"], 0.3);                                  // lean over to the other side...
  yield* until(["action", "down"], (s) => s.player.climbHeight <= 0);    // ...and paint another one
  yield* until(["down"], (s) => s.player.state === "walking");
  __game.set({ cat: { sleepTimer: 0.3 } });                              // the cat wakes up
  yield* until(["left"], (s) => s.player.x <= 236);                      // refill at the bucket
  yield* hold([], 0.5);
  yield* until(["right"], (s) => s.cat.state === "carried");             // catch the cat...
  yield* until(["right"], (s) => s.cat.state === "sleeping");            // ...and put it back to bed
  __game.set({ cat: { sleepTimer: Infinity } });
  yield* until(["left"], (s) => s.player.x <= ladderCentre(s) + 4);
  yield* hold([], 0.1);
  yield* hold(["action"], 0.1);                                          // grab the ladder...
  yield* until(["action", "right"], (s) => s.ladder.x >= 615);           // ...and move it
  yield* hold([], 0.2);
  yield* until(["right"], (s) => s.player.x >= ladderCentre(s));
  yield* until(["up"], (s) => s.player.state === "climbing");
  yield* until(["action", "up"], (s) => s.player.climbHeight >= s.ladder.height - 5);  // one more flag
  yield* hold([], 1.2);
})();
window.__tick = () => { const step = __demo.next(); __game.step(1); return !step.done; };
`;

const framesDir = mkdtempSync(path.join(tmpdir(), "anubis-frames-"));
const site = await serveGame(siteDir);
const browser = await launchBrowser();
try {
  const game = await GameDriver.open(browser, site.url);
  await game.evaluate(DEMO);

  if (check) {
    // The demo throws when a step times out; without drawing, it plays in a moment.
    await game.evaluate("window.__gameHeadless = true;");
    let frames = 0;
    while (await game.evaluate("__tick()")) frames++;
    if (browser.errors.length) throw new Error(`page errors:\n${browser.errors.join("\n")}`);
    console.log(`The demo plays to its end (${(frames / 60).toFixed(1)} s).`);
    process.exitCode = 0;
  } else {
    let frame = 0;
    let captured = 0;
    // Recording the GIF: every frame drawn, every 4th captured.
    while (await game.evaluate("__tick()")) {
      if (frame++ % FRAMES_PER_CAPTURE !== 0) continue;
      const dataUrl = await game.evaluate("document.getElementById('game').toDataURL('image/png')");
      const file = path.join(framesDir, `frame-${String(captured++).padStart(4, "0")}.png`);
      writeFileSync(file, Buffer.from(dataUrl.split(",")[1], "base64"));
    }
    if (browser.errors.length) throw new Error(`page errors:\n${browser.errors.join("\n")}`);
    console.log(`Captured ${captured} frames (${(frame / 60).toFixed(1)} s), encoding ${path.relative(root, output)} ...`);

    execFileSync(magick, [
      "-delay", `100x${FPS * 100}`,
      path.join(framesDir, "frame-*.png"),
      "-resize", "640x",
      "-dither", "None",
      "-colors", "160",
      "-layers", "Optimize",
      "-loop", "0",
      output
    ], { stdio: "inherit" });
  }
} finally {
  await browser.close();
  await site.close();
  rmSync(framesDir, { recursive: true, force: true });
}
