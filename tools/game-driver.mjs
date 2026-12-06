// One interface for the browser tools to drive the game through its debug API
// (`window.anubis`, see crates/game-web/src/debug.rs). It also supported the
// JavaScript version of v1.0.0 until that was removed in v1.1.0.
//
// The driver lives inside the page as `window.__game`, so scripts that run in
// the page (the playtest's player, the demo, the parity scenarios) call it
// directly, frame by frame, without a round trip to Node for each frame:
//
//   __game.state()          the state, in the shape of `anubis.state()`
//   __game.set(patch)       changes the state, as `anubis.set(patch)`
//   __game.press(held)      holds exactly these of "left", "right", "up", "down", "action"
//   __game.step(frames)     advances time by `frames` frames of 1/60 s (and draws them,
//                           unless `window.__gameHeadless` is set)
//   __game.selectPaint(id), __game.cyclePaint(step), __game.reset()
//   __game.paintLayer()     the paint on the wall, RGBA, WALL.width × WALL.height
//   __game.coverage()       a summary of the paint layer (see below)
//   __game.unpaintedAreas() where paint is still thin, in areas of 20 × 20 pixels
//
// `GameDriver` offers the same from Node. The game runs with the deterministic
// time of tools/browser.mjs; `step` drives its main loop.
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
// Where `make site` puts the built game.
export const DEFAULT_SITE = path.join(root, "result-site", "share", "anubis-must-paint-the-wall");

// ---- Command-line options -------------------------------------------------------------

// Reads `--site DIR` (the built game, default: what `make site` builds) from the
// arguments; returns it and the remaining arguments.
export const parseSiteArgs = (args) => {
  const rest = [];
  let site = DEFAULT_SITE;
  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--site") site = path.resolve(args[++i]);
    else if (args[i].startsWith("--site=")) site = path.resolve(args[i].slice("--site=".length));
    else rest.push(args[i]);
  }
  return { site, rest };
};

// ---- A static HTTP server for the WASM site ---------------------------------------------

const CONTENT_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json",
  ".webmanifest": "application/manifest+json",
  ".wasm": "application/wasm", // needed for WebAssembly.instantiateStreaming
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".mp3": "audio/mpeg"
};

// Serves the files in `dir` on a free port of 127.0.0.1; WebAssembly cannot be loaded from file://.
export const startStaticServer = async (dir) => {
  const server = createServer((request, response) => {
    const urlPath = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    let file = path.join(dir, path.normalize(urlPath));
    if (!file.startsWith(dir)) {
      response.writeHead(403).end();
      return;
    }
    if (existsSync(file) && statSync(file).isDirectory()) file = path.join(file, "index.html");
    if (!existsSync(file)) {
      response.writeHead(404).end("not found");
      return;
    }
    response.writeHead(200, {
      "Content-Type": CONTENT_TYPES[path.extname(file)] ?? "application/octet-stream",
      "Cache-Control": "no-store"
    });
    createReadStream(file).pipe(response);
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  return {
    url: `http://127.0.0.1:${server.address().port}/`,
    close: () => new Promise((resolve) => server.close(resolve))
  };
};

// Serves the built game over HTTP (browsers don't load WebAssembly from file://): `{ url, close }`.
export const serveGame = async (site = DEFAULT_SITE) => {
  if (!existsSync(path.join(site, "index.html"))) {
    throw new Error(`no game in ${site}: build it with \`make site\` or pass --site DIR`);
  }
  return startStaticServer(path.resolve(site));
};

// ---- The driver inside the page ---------------------------------------------------------

// Constants of the wall (as in game-core's layout.rs) and the helpers built on `paintLayer()`.
const COMMON_DRIVER = `
  const WALL = { x: 60, y: 40, width: 680, height: 350 };
  const WINDOWS = [
    { x: 150, y: 78, width: 92, height: 92 },
    { x: 438, y: 78, width: 92, height: 92 }
  ];
  const MAX_PAINT = 100;
  const COVERAGE_SAMPLE_STEP = 4;
  // Pixels at least this opaque count as painted (of 255).
  const OPAQUE = 200;
  const isInWindow = (wx, wy) =>
    WINDOWS.some((w) => wx >= w.x && wx < w.x + w.width && wy >= w.y && wy < w.y + w.height);
  const forEachPaintableSample = (fn) => {
    for (let wy = 0; wy < WALL.height; wy += COVERAGE_SAMPLE_STEP)
      for (let wx = 0; wx < WALL.width; wx += COVERAGE_SAMPLE_STEP) if (!isInWindow(wx, wy)) fn(wx, wy);
  };

  // The state is read at most once per frame; anything that changes it forgets it.
  let cachedState = null;
  const changed = () => (cachedState = null);
  const driver = {
    WALL,
    WINDOWS,
    MAX_PAINT,
    state: () => (cachedState ??= readState()),
    set: (patch) => (setState(patch), changed()),
    press: (held) => (pressKeys(new Set(held)), changed()),
    // Headless: advance only the game, without drawing (for the playtest, where only the result matters).
    step: (frames = 1) => (window.__gameHeadless ? anubis.step(frames) : window.__step(frames), changed()),
    selectPaint: (id) => (selectPaintById(id), changed()),
    cyclePaint: (step) => (cyclePaintBy(step), changed()),
    reset: () => (resetGameState(), changed()),
    paintLayer: () => readPaintLayer(),

    // On the sampled wall pixels, as the game measures coverage: the mean opacity and the share
    // of nearly opaque pixels (in percent), and the mean colour of those (0 to 255 each). Only
    // nearly opaque pixels count for the colour: the canvas stores colours premultiplied with
    // their opacity, which makes the colours of faint pixels coarse.
    coverage() {
      const pixels = readPaintLayer();
      let samples = 0;
      let alphaSum = 0;
      let opaque = 0;
      const colourSum = [0, 0, 0];
      forEachPaintableSample((wx, wy) => {
        const i = (wy * WALL.width + wx) * 4;
        const alpha = pixels[i + 3];
        samples++;
        alphaSum += alpha / 255;
        if (alpha < OPAQUE) return;
        opaque++;
        for (let c = 0; c < 3; c++) colourSum[c] += pixels[i + c];
      });
      return {
        meanAlpha: (100 * alphaSum) / samples,
        opaquePercent: (100 * opaque) / samples,
        meanColour: colourSum.map((sum) => (opaque ? sum / opaque : 0))
      };
    },

    // Wall-local areas of 20 × 20 pixels with more than three thinly painted samples, as "x,y:samples".
    unpaintedAreas() {
      const pixels = readPaintLayer();
      const areas = {};
      forEachPaintableSample((wx, wy) => {
        if (pixels[(wy * WALL.width + wx) * 4 + 3] >= OPAQUE) return;
        const key = Math.floor(wx / 20) * 20 + "," + Math.floor(wy / 20) * 20;
        areas[key] = (areas[key] ?? 0) + 1;
      });
      return Object.entries(areas).filter(([, n]) => n > 3).map(([area, n]) => area + ":" + n);
    }
  };
  window.__game = driver;
`;

// The game's debug API, wrapped in the driver's interface.
const RUST_DRIVER = `(() => {
  const readState = () => anubis.state();
  const setState = (patch) => anubis.set(patch);
  const pressKeys = (held) =>
    anubis.setInput({
      left: held.has("left"),
      right: held.has("right"),
      up: held.has("up"),
      down: held.has("down"),
      action: held.has("action")
    });
  const selectPaintById = (id) => anubis.selectPaint(id);
  const cyclePaintBy = (step) => anubis.cyclePaint(step);
  const resetGameState = () => anubis.reset();
  const readPaintLayer = () => anubis.paintLayer();
  ${COMMON_DRIVER}
  // From now on only the tool's input counts, not the (headless) keyboard.
  pressKeys(new Set());
})();`;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Waits until the page has started the game: the WASM module loads asynchronously.
const waitForGame = async (browser) => {
  const ready = "typeof anubis === 'object' && anubis.state() !== null";
  for (let attempt = 0; ; attempt++) {
    if (await browser.evaluate(`(() => { try { return ${ready}; } catch { return false; } })()`)) return;
    if (browser.errors.length) throw new Error(`the page failed:\n${browser.errors.join("\n")}`);
    if (attempt > 200) throw new Error("the game did not start");
    await sleep(50);
  }
};

// A JavaScript literal for `value`, like JSON but keeping infinite numbers (e.g. an endless day).
const toLiteral = (value) =>
  JSON.stringify(value, (_key, x) => (x === Infinity ? "@Infinity" : x === -Infinity ? "@-Infinity" : x))
    .replaceAll('"@Infinity"', "Infinity")
    .replaceAll('"@-Infinity"', "-Infinity");

// The game in a browser tab, from Node.
export class GameDriver {
  constructor(browser) {
    this.browser = browser;
  }

  // Opens the game at `url` (from `serveGame`) in `browser` and installs the driver.
  static async open(browser, url, viewport) {
    await browser.open(url, viewport);
    await waitForGame(browser);
    await browser.evaluate(RUST_DRIVER);
    return new GameDriver(browser);
  }

  evaluate(expression) {
    return this.browser.evaluate(expression);
  }

  #call(method, ...args) {
    return this.evaluate(`__game.${method}(${args.map(toLiteral).join(", ")})`);
  }

  state() {
    return this.#call("state");
  }

  set(patch) {
    return this.#call("set", patch);
  }

  press(held) {
    return this.#call("press", held);
  }

  step(frames = 1) {
    return this.#call("step", frames);
  }

  selectPaint(id) {
    return this.#call("selectPaint", id);
  }

  reset() {
    return this.#call("reset");
  }

  // The paint layer as a Buffer of RGBA bytes (it travels base64-encoded).
  async paintLayer() {
    const base64 = await this.evaluate(`(() => {
      const bytes = __game.paintLayer();
      let text = "";
      for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      return btoa(text);
    })()`);
    return Buffer.from(base64, "base64");
  }

  coverage() {
    return this.#call("coverage");
  }

  unpaintedAreas() {
    return this.#call("unpaintedAreas");
  }
}
