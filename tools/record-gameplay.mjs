#!/usr/bin/env node
// Records the scripted demo below in headless Chromium and writes
// dist/gameplay.gif, which the deployment publishes next to the game. Needs
// Chromium (CHROMIUM=...) and ImageMagick (MAGICK=...).
//
//   node tools/record-gameplay.mjs [output.gif]
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { launchBrowser } from "./browser.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const output = path.resolve(process.argv[2] ?? path.join(root, "dist", "gameplay.gif"));
mkdirSync(path.dirname(output), { recursive: true });
const magick = process.env.MAGICK || "magick";
const FPS = 15;
const FRAMES_PER_CAPTURE = 60 / FPS;

// The demo runs inside the page as a generator; every yield is one 60 fps frame.
const DEMO = `
window.__demo = (function* () {
  const CODES = ["Space", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];
  const press = (held) => CODES.forEach((code) => (keys[code] = held.includes(code)));
  function* hold(held, seconds) { press(held); for (let i = 0; i < seconds * 60; i++) yield; }
  function* until(held, done, maxFrames = 900) {
    press(held);
    for (let i = 0; !done(); i++) {
      if (i >= maxFrames) throw new Error("demo step timed out: " + done);
      yield;
    }
  }

  selectPaint("trans-flag");
  game.elapsed = 0.66 * CFG.dayLength; // late afternoon: the sun sets in the right window
  cat.sleepTimer = Infinity;
  yield* hold([], 0.4);
  yield* until(["Space", "ArrowRight"], () => player.x >= 380);  // paint the bottom stripes
  yield* until(["ArrowRight"], () => player.x >= ladder.x + ladder.width / 2);
  yield* until(["ArrowUp"], () => player.state === "climbing");
  yield* until(["Space", "ArrowUp"], () => player.climbHeight >= ladder.height - 5);  // a full flag
  yield* hold(["Space", "ArrowLeft"], 0.3);                      // lean over to the other side...
  yield* until(["Space", "ArrowDown"], () => player.climbHeight <= 0);  // ...and paint another one
  yield* until(["ArrowDown"], () => player.state === "walking");
  cat.sleepTimer = 0.3;                                          // the cat wakes up
  yield* until(["ArrowLeft"], () => player.x <= 236);            // refill at the bucket
  yield* hold([], 0.5);
  yield* until(["ArrowRight"], () => cat.state === "carried");   // catch the cat...
  yield* until(["ArrowRight"], () => cat.state === "sleeping");  // ...and put it back to bed
  cat.sleepTimer = Infinity;
  yield* until(["ArrowLeft"], () => player.x <= ladder.x + ladder.width / 2 + 4);
  yield* hold([], 0.1);
  yield* hold(["Space"], 0.1);                                   // grab the ladder...
  yield* until(["Space", "ArrowRight"], () => ladder.x >= 615);  // ...and move it
  yield* hold([], 0.2);
  yield* until(["ArrowRight"], () => player.x >= ladder.x + ladder.width / 2);
  yield* until(["ArrowUp"], () => player.state === "climbing");
  yield* until(["Space", "ArrowUp"], () => player.climbHeight >= ladder.height - 5);  // one more flag
  yield* hold([], 1.2);
})();
window.__tick = () => { const step = __demo.next(); __step(1); return !step.done; };
`;

const framesDir = mkdtempSync(path.join(tmpdir(), "anubis-frames-"));
const browser = await launchBrowser();
try {
  await browser.open(pathToFileURL(path.join(root, "index.html")).href);
  await browser.evaluate(DEMO);

  let frame = 0;
  let captured = 0;
  while (await browser.evaluate("__tick()")) {
    if (frame++ % FRAMES_PER_CAPTURE !== 0) continue;
    const dataUrl = await browser.evaluate("document.getElementById('game').toDataURL('image/png')");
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
} finally {
  await browser.close();
  rmSync(framesDir, { recursive: true, force: true });
}
