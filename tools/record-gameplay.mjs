#!/usr/bin/env node
// Records the scripted demo below in headless Chromium and writes
// docs/gameplay.gif. Needs Chromium (CHROMIUM=...) and ImageMagick (MAGICK=...).
//
//   node tools/record-gameplay.mjs [output.gif]
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { launchBrowser } from "./browser.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const output = path.resolve(process.argv[2] ?? path.join(root, "docs", "gameplay.gif"));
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

  cat.sleepTimer = Infinity;
  yield* hold([], 0.4);
  yield* until(["Space", "ArrowRight"], () => player.x >= 395);  // paint along the bottom
  yield* hold([], 0.15);
  yield* hold(["Space"], 0.1);                                   // grab the ladder...
  yield* until(["Space", "ArrowRight"], () => ladder.x >= 610);  // ...and carry it
  yield* hold([], 0.2);
  yield* until(["ArrowRight"], () => player.x >= ladder.x + ladder.width / 2);
  yield* until(["ArrowUp"], () => player.state === "climbing");
  yield* until(["Space", "ArrowUp"], () => player.climbHeight >= 230);  // paint while climbing
  cat.sleepTimer = 0.2;                                          // the cat wakes up...
  yield* hold(["Space", "ArrowLeft"], 0.35);
  yield* until(["Space", "ArrowDown"], () => player.climbHeight <= 90);
  yield* until(["ArrowDown"], () => player.state === "walking");
  yield* until(["ArrowLeft"], () => cat.state === "carried");    // ...gets caught...
  yield* until(["ArrowRight"], () => cat.state === "sleeping");  // ...and goes back to bed
  cat.sleepTimer = Infinity;
  yield* hold([], 0.2);
  yield* until(["ArrowLeft"], () => player.x <= 236);            // refill at the bucket
  yield* hold([], 0.5);
  yield* until(["Space", "ArrowLeft"], () => player.x <= 80);    // paint some more
  yield* hold([], 0.8);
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
    "-colors", "96",
    "-layers", "Optimize",
    "-loop", "0",
    output
  ], { stdio: "inherit" });
} finally {
  await browser.close();
  rmSync(framesDir, { recursive: true, force: true });
}
