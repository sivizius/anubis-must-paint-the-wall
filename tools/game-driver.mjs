// One interface for the browser tools to drive either version of the game:
// the JavaScript version (index.html + game.js, through its globals) and the
// Rust/WebAssembly version (through its debug API, `window.anubis`, see
// crates/game-web/src/debug.rs).
//
// The driver lives inside the page as `window.__game`, so scripts that run in
// the page (the playtest's player, the demo, the parity scenarios) call it
// directly, frame by frame, without a round trip to Node for each frame:
//
//   __game.state()          the state, in the shape of `anubis.state()`
//   __game.set(patch)       changes the state, as `anubis.set(patch)`
//   __game.press(held)      holds exactly these of "left", "right", "up", "down", "action"
//   __game.step(frames)     advances time by `frames` frames of 1/60 s (and draws them)
//   __game.selectPaint(id), __game.cyclePaint(step), __game.reset()
//   __game.paintLayer()     the paint on the wall, RGBA, WALL.width × WALL.height
//   __game.coverage()       a summary of the paint layer (see below)
//   __game.unpaintedAreas() where paint is still thin, in areas of 20 × 20 pixels
//
// `GameDriver` offers the same from Node. Both versions run with the
// deterministic time of tools/browser.mjs; `step` drives their own main loops.
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
export const VERSIONS = ["js", "rust"];
// Where `nix build .#wasm` puts the Rust version's site.
export const DEFAULT_RUST_SITE = path.join(root, "result", "share", "anubis-must-paint-the-wall-wasm");

// ---- Command-line options -------------------------------------------------------------

// Reads `--version js|rust` and `--rust-site DIR` from the arguments; returns them and the
// remaining arguments.
export const parseVersionArgs = (args) => {
  const rest = [];
  let version = "js";
  let rustSite = DEFAULT_RUST_SITE;
  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--version") version = args[++i];
    else if (args[i].startsWith("--version=")) version = args[i].slice("--version=".length);
    else if (args[i] === "--rust-site") rustSite = path.resolve(args[++i]);
    else if (args[i].startsWith("--rust-site=")) rustSite = path.resolve(args[i].slice("--rust-site=".length));
    else rest.push(args[i]);
  }
  if (!VERSIONS.includes(version)) throw new Error(`unknown version "${version}": use one of ${VERSIONS.join(", ")}`);
  return { version, rustSite, rest };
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
  ".png": "image/png"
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

// Where a version of the game can be opened: `{ url, close }`. The Rust version gets its own server.
export const serveGame = async (version, { rustSite = DEFAULT_RUST_SITE } = {}) => {
  if (version === "js") return { url: pathToFileURL(path.join(root, "index.html")).href, close: async () => {} };
  if (!existsSync(path.join(rustSite, "index.html"))) {
    throw new Error(`no Rust version in ${rustSite}: build it with \`nix build .#wasm\` or pass --rust-site DIR`);
  }
  return startStaticServer(path.resolve(rustSite));
};

// ---- The driver inside the page ---------------------------------------------------------

// Shared by both versions: constants of the wall (the same in game.js and game-core's
// layout.rs) and the helpers built on `paintLayer()`.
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
    step: (frames = 1) => (window.__step(frames), changed()),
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

// The JavaScript version: its globals, named as in the debug API of the Rust version.
const JS_DRIVER = `(() => {
  const readState = () => ({
    player: {
      x: player.x,
      climbHeight: player.climbHeight,
      state: player.state,
      facing: player.facing,
      facingWall: player.facingWall,
      paint: player.paint,
      holdingCatFor: player.holdingCatFor
    },
    ladder: { x: ladder.x, width: ladder.width, height: ladder.height },
    cat: { x: cat.x, state: cat.state, facing: cat.facing, sleepTimer: cat.sleepTimer },
    bucket: { x: bucket.x, knockedOver: bucket.knockedOver, angle: bucket.angle, spill: bucket.spill },
    bed: { x: bed.x, width: bed.width },
    game: {
      over: game.over,
      outcome: game.outcome,
      elapsed: game.elapsed,
      dayProgress: dayProgress(),
      paintedPercent: game.paintedPercent,
      sceneTime
    },
    paint: { id: paintSelection.id, customColor: CUSTOM_PAINT.color },
    config: { ...CFG }
  });
  // Only what anubis.set accepts, so that a tool cannot do more on one version than on the other.
  const setState = (patch) => {
    if (patch.elapsed !== undefined) game.elapsed = patch.elapsed;
    const pick = (target, source, names) =>
      names.forEach((name) => source?.[name] !== undefined && (target[name] = source[name]));
    pick(player, patch.player, ["x", "climbHeight", "paint", "holdingCatFor"]);
    pick(ladder, patch.ladder, ["x"]);
    pick(cat, patch.cat, ["x", "sleepTimer"]);
    pick(CFG, patch.config, Object.keys(CFG));
  };
  const pressKeys = (held) => {
    keys.ArrowLeft = held.has("left");
    keys.ArrowRight = held.has("right");
    keys.ArrowUp = held.has("up");
    keys.ArrowDown = held.has("down");
    keys.Space = held.has("action");
  };
  const selectPaintById = (id) => selectPaint(id);
  const cyclePaintBy = (step) => cyclePaint(step);
  const resetGameState = () => resetGame();
  const readPaintLayer = () => paintCtx.getImageData(0, 0, WALL.width, WALL.height).data;
  ${COMMON_DRIVER}
})();`;

// The Rust version, through window.anubis.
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
const waitForGame = async (browser, version) => {
  const ready = version === "js" ? "typeof player === 'object'" : "typeof anubis === 'object' && anubis.state() !== null";
  for (let attempt = 0; ; attempt++) {
    if (await browser.evaluate(`(() => { try { return ${ready}; } catch { return false; } })()`)) return;
    if (browser.errors.length) throw new Error(`the page failed:\n${browser.errors.join("\n")}`);
    if (attempt > 200) throw new Error(`the ${version} version did not start`);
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
  constructor(browser, version) {
    this.browser = browser;
    this.version = version;
  }

  // Opens the game at `url` (from `serveGame`) in `browser` and installs the driver.
  static async open(browser, version, url, viewport) {
    await browser.open(url, viewport);
    await waitForGame(browser, version);
    await browser.evaluate(version === "js" ? JS_DRIVER : RUST_DRIVER);
    return new GameDriver(browser, version);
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
