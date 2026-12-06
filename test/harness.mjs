// Runs game.js in a Node VM with a minimal fake browser: no real rendering,
// but deterministic time, seeded randomness and scriptable input.
import { readFileSync } from "node:fs";
import vm from "node:vm";

const GAME_SOURCE = readFileSync(new URL("../game.js", import.meta.url), "utf8");
const FRAME_MS = 1000 / 60;

// Turns a fill style into a pixel value from 1 to 255, so that different
// colours give different "pixels".
const pixelValueOf = (style) => {
  const text = String(style);
  let hash = 0;
  for (const char of text) hash = (hash * 31 + char.charCodeAt(0)) % 255;
  return hash + 1;
};

// A 2D context that ignores drawing, except that it models the whole canvas
// as one pixel: getImageData reports the last colour filled in (0 = clear).
// `fills` lists the fill styles used for normal (not erasing) fills.
const createFakeContext = () => {
  const state = { pixel: 0, fills: [], globalCompositeOperation: "source-over", fillStyle: "#000" };
  const stack = [];
  // save()/restore() cover the drawing settings, not the pixels.
  const methods = {
    save: () => stack.push({ globalCompositeOperation: state.globalCompositeOperation, fillStyle: state.fillStyle }),
    restore: () => Object.assign(state, stack.pop()),
    clearRect: () => (state.pixel = 0),
    fillRect: () => {
      if (state.globalCompositeOperation === "destination-out") return;
      state.pixel = pixelValueOf(state.fillStyle);
      state.fills.push(state.fillStyle);
    },
    getImageData: (_x, _y, width, height) => ({
      data: new Uint8ClampedArray(width * height * 4).fill(state.pixel)
    }),
    createLinearGradient: () => ({ addColorStop() {} }),
    createRadialGradient: () => ({ addColorStop() {} })
  };
  return new Proxy(state, {
    get: (target, prop) => (prop in methods ? methods[prop] : prop in target ? target[prop] : () => {}),
    set: (target, prop, value) => {
      target[prop] = value;
      return true;
    }
  });
};

class FakeElement {
  constructor() {
    this.style = {};
    this.dataset = {};
    this.listeners = {};
    this.classes = new Set();
    this.classList = {
      add: (c) => this.classes.add(c),
      remove: (c) => this.classes.delete(c),
      toggle: (c, on) => (on ? this.classes.add(c) : this.classes.delete(c))
    };
    this.width = 300;
    this.height = 150;
    this.clientWidth = 800;
    this.clientHeight = 450;
    this.rect = { left: 0, top: 0, width: 800, height: 450 };
  }
  addEventListener(type, fn) {
    this.listeners[type] ??= [];
    this.listeners[type].push(fn);
  }
  dispatch(type, event = {}) {
    const e = { preventDefault() {}, pointerId: 1, ...event };
    this[`on${type}`]?.(e);
    for (const fn of this.listeners[type] ?? []) fn(e);
  }
  getBoundingClientRect() {
    return { ...this.rect, right: this.rect.left + this.rect.width, bottom: this.rect.top + this.rect.height };
  }
  getContext() {
    this.context ??= createFakeContext();
    return this.context;
  }
  setPointerCapture() {}
  querySelectorAll() {
    return [];
  }
}

/** A localStorage replacement that lives in memory; share it between games to test persistence. */
export function createMemoryStorage() {
  const items = new Map();
  return {
    getItem: (key) => (items.has(key) ? items.get(key) : null),
    setItem: (key, value) => items.set(key, String(value)),
    removeItem: (key) => items.delete(key)
  };
}

/** A gamepad in the "standard" layout, with nothing pressed. Change `buttons` and `axes` to play. */
export function createGamepad() {
  return {
    connected: true,
    mapping: "standard",
    axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 }))
  };
}

export function createGame({ seed = 1, storage, gamepads = [] } = {}) {
  let now = 0;
  let frameQueue = [];
  const windowListeners = {};
  const documentListeners = {};
  const elements = { game: new FakeElement(), "btn-paint": new FakeElement(), dpad: new FakeElement() };
  elements.dpad.rect = { left: 0, top: 0, width: 132, height: 132 };
  elements["custom-color"] = Object.assign(new FakeElement(), { value: "#000000" });

  const listen = (registry) => (type, fn) => {
    registry[type] ??= [];
    registry[type].push(fn);
  };

  const sandbox = {
    document: {
      hidden: false,
      getElementById: (id) => elements[id] ?? null,
      createElement: () => new FakeElement(),
      addEventListener: listen(documentListeners)
    },
    innerWidth: 800,
    innerHeight: 450,
    devicePixelRatio: 1,
    navigator: { getGamepads: () => gamepads },
    localStorage: storage,
    performance: { now: () => now },
    requestAnimationFrame: (cb) => frameQueue.push(cb),
    addEventListener: listen(windowListeners)
  };
  sandbox.window = sandbox;
  const context = vm.createContext(sandbox);

  let randomState = seed;
  context.__random = () => {
    randomState = (randomState * 16807) % 2147483647;
    return randomState / 2147483647;
  };
  vm.runInContext("Math.random = __random;", context);
  vm.runInContext(GAME_SOURCE, context, { filename: "game.js" });

  const fireWindow = (type, event) => {
    for (const fn of windowListeners[type] ?? []) fn(event);
  };

  return {
    elements,
    gamepads,
    /** Evaluates an expression inside the game's global scope. */
    eval: (expression) => vm.runInContext(expression, context),
    /** Like eval, but copies the result out of the VM (for deepEqual). */
    json: (expression) => JSON.parse(vm.runInContext(`JSON.stringify(${expression})`, context)),
    /** Advances the game by the given number of 60 fps frames. */
    step(frames = 1) {
      for (let i = 0; i < frames; i++) {
        now += FRAME_MS;
        const callbacks = frameQueue;
        frameQueue = [];
        for (const cb of callbacks) cb(now);
      }
    },
    seconds: (s) => Math.round(s * 60),
    keyDown: (code) => fireWindow("keydown", { code, preventDefault() {} }),
    keyUp: (code) => fireWindow("keyup", { code, preventDefault() {} }),
    fireWindow
  };
}
