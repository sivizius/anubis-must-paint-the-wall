// Runs game.js in a Node VM with a minimal fake browser: no real rendering,
// but deterministic time, seeded randomness and scriptable input.
import { readFileSync } from "node:fs";
import vm from "node:vm";

const GAME_SOURCE = readFileSync(new URL("../game.js", import.meta.url), "utf8");
const FRAME_MS = 1000 / 60;

// A 2D context that ignores drawing, except that it remembers whether paint
// was applied, so getImageData can report "painted" pixels.
const createFakeContext = () => {
  const state = { painted: false, globalCompositeOperation: "source-over", fillStyle: "#000" };
  const stack = [];
  // save()/restore() cover the drawing settings, not the pixels.
  const methods = {
    save: () => stack.push({ globalCompositeOperation: state.globalCompositeOperation, fillStyle: state.fillStyle }),
    restore: () => Object.assign(state, stack.pop()),
    clearRect: () => (state.painted = false),
    fillRect: () => {
      if (state.globalCompositeOperation !== "destination-out" && state.fillStyle === "#0284c7") state.painted = true;
    },
    getImageData: (x, y, width, height) => ({
      data: new Uint8ClampedArray(width * height * 4).fill(state.painted ? 255 : 0)
    }),
    createLinearGradient: () => ({ addColorStop() {} })
  };
  return new Proxy(state, {
    get: (target, prop) => (prop in methods ? methods[prop] : prop in target ? target[prop] : () => {}),
    set: (target, prop, value) => ((target[prop] = value), true)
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
    (this.listeners[type] ??= []).push(fn);
  }
  dispatch(type, event = {}) {
    const e = { preventDefault() {}, pointerId: 1, ...event };
    this[`on${type}`]?.(e);
    (this.listeners[type] ?? []).forEach((fn) => fn(e));
  }
  getBoundingClientRect() {
    return { ...this.rect, right: this.rect.left + this.rect.width, bottom: this.rect.top + this.rect.height };
  }
  getContext() {
    return (this.context ??= createFakeContext());
  }
  setPointerCapture() {}
  querySelectorAll() {
    return [];
  }
}

export function createGame({ seed = 1 } = {}) {
  let now = 0;
  let frameQueue = [];
  const windowListeners = {};
  const documentListeners = {};
  const elements = { game: new FakeElement(), "btn-paint": new FakeElement(), dpad: new FakeElement() };
  elements.dpad.rect = { left: 0, top: 0, width: 132, height: 132 };

  const sandbox = {
    document: {
      hidden: false,
      getElementById: (id) => elements[id] ?? null,
      createElement: () => new FakeElement(),
      addEventListener: (type, fn) => (documentListeners[type] ??= []).push(fn)
    },
    innerWidth: 800,
    innerHeight: 450,
    devicePixelRatio: 1,
    performance: { now: () => now },
    requestAnimationFrame: (cb) => frameQueue.push(cb),
    addEventListener: (type, fn) => (windowListeners[type] ??= []).push(fn)
  };
  sandbox.window = sandbox;
  const context = vm.createContext(sandbox);

  let randomState = seed;
  context.__random = () => (randomState = (randomState * 16807) % 2147483647) / 2147483647;
  vm.runInContext("Math.random = __random;", context);
  vm.runInContext(GAME_SOURCE, context, { filename: "game.js" });

  const fireWindow = (type, event) => (windowListeners[type] ?? []).forEach((fn) => fn(event));

  return {
    elements,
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
        callbacks.forEach((cb) => cb(now));
      }
    },
    seconds: (s) => Math.round(s * 60),
    keyDown: (code) => fireWindow("keydown", { code, preventDefault() {} }),
    keyUp: (code) => fireWindow("keyup", { code, preventDefault() {} }),
    fireWindow
  };
}
