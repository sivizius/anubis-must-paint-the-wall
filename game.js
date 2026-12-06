// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

const CFG = {
  // How long a whole day lasts, in seconds: from before sunrise until the
  // night is complete. An automated player (tools/playtest.mjs) needs about
  // 3 minutes (163-242 s over 9 runs); people need longer, so the day lasts 5.
  dayLength: 300,
  playerSpeed: 220,
  climbSpeed: 170,
  climbSideSpeed: 95,
  ladderMoveMult: 0.75,
  carrySpeedMult: 0.9,
  // After holding the cat this long (seconds), Anubis sits down to pet it.
  petCatAfter: 30,
  catSpeed: 80,
  catSleepMin: 6,
  catSleepMax: 12,
  paintCoatRate: 8.5,
  paintDrainRate: 22,
  refillRate: 300,
  brushRadius: 22,
  ladderGap: 6,
  coverageTolerance: 0.04
};

const COLOR = {
  background: "#09090b",
  fur: "#18181b", // Anubis and the cat
  gold: "#eab308",
  brightGold: "#facc15",
  darkGold: "#ca8a04",
  linen: "#f4f4f5",
  wall: "#e4e4e7",
  emptyBrush: "#3f3f46",
  shadow: "rgba(0,0,0,0.3)",
  danger: "#ef4444",
  accent: "#0284c7",
  highlight: "#38bdf8"
};

// Paints to choose from. A paint is either a single colour, or horizontal
// stripes across the wall: the brush then picks the colour of the stripe it
// is painting on by itself.
const TRANS_FLAG_STRIPES = ["#5bcefa", "#f5a9b8", "#ffffff", "#f5a9b8", "#5bcefa"];
const CUSTOM_PAINT = { id: "custom", name: "Custom colour", color: "#14b8a6", custom: true };
const PAINTS = [
  { id: "trans-flag", name: "Trans pride flag", stripes: TRANS_FLAG_STRIPES },
  { id: "blue", name: "Blue", color: "#0284c7" },
  { id: "red", name: "Red", color: "#dc2626" },
  { id: "orange", name: "Orange", color: "#ea580c" },
  { id: "yellow", name: "Yellow", color: "#facc15" },
  { id: "green", name: "Green", color: "#16a34a" },
  { id: "purple", name: "Purple", color: "#9333ea" },
  { id: "pink", name: "Pink", color: "#ec4899" },
  CUSTOM_PAINT
];
const DEFAULT_PAINT_ID = "trans-flag";
const PAINT_STORAGE_KEY = "anubis-must-paint-the-wall.paint";

// Paint swatches in the top right corner of the HUD (view coordinates).
const PAINT_SWATCHES = { x: 584, y: 11, size: 18, gap: 5 };
const paintSwatchRect = (index) => ({
  x: PAINT_SWATCHES.x + index * (PAINT_SWATCHES.size + PAINT_SWATCHES.gap),
  y: PAINT_SWATCHES.y,
  width: PAINT_SWATCHES.size,
  height: PAINT_SWATCHES.size
});
// The area that reacts to clicks and taps is a bit larger than the swatch.
const paintSwatchHitRect = (index) => {
  const rect = paintSwatchRect(index);
  const padX = PAINT_SWATCHES.gap / 2;
  return { x: rect.x - padX, y: 0, width: rect.width + 2 * padX, height: rect.y + rect.height + 10 };
};

const FONT = "system-ui,sans-serif";
const FULL_CIRCLE = Math.PI * 2;

// The game is drawn in a fixed 800x450 coordinate space, scaled to fit the window.
const VIEW_WIDTH = 800;
const VIEW_HEIGHT = 450;

// The wall that has to be painted, in view coordinates.
const WALL = { x: 60, y: 40, width: 680, height: 350 };
// Windows, in wall-local coordinates. They cannot be painted.
const WINDOWS = [
  { x: 150, y: 78, width: 92, height: 92 },
  { x: 438, y: 78, width: 92, height: 92 }
];
// Top edge of the floor strip and the line that characters stand on.
const FLOOR_Y = WALL.y + WALL.height;
const GROUND_Y = FLOOR_Y + 12;

// Coverage is estimated by sampling every n-th pixel in both directions.
const COVERAGE_SAMPLE_STEP = 4;
const MAX_PAINT = 100;

const PlayerState = Object.freeze({
  WALKING: "walking",
  MOVING_LADDER: "moving-ladder",
  CLIMBING: "climbing",
  CARRYING_CAT: "carrying-cat",
  PETTING_CAT: "petting-cat" // sitting cross-legged with the cat on his lap
});

const CatState = Object.freeze({
  SLEEPING: "sleeping",
  WALKING: "walking",
  CARRIED: "carried"
});

// ---------------------------------------------------------------------------
// Canvas setup
// ---------------------------------------------------------------------------

const canvas = document.getElementById("game");
const ctx = canvas.getContext("2d");

// Off-screen layer holding the paint applied to the wall (wall-local coordinates).
const paintLayer = document.createElement("canvas");
paintLayer.width = WALL.width;
paintLayer.height = WALL.height;
const paintCtx = paintLayer.getContext("2d");

// Scale and offset mapping view coordinates to canvas pixels.
let viewport = { scale: 1, offsetX: 0, offsetY: 0 };

// A native colour picker for the custom paint. It is an invisible element
// placed over the custom paint swatch, so tapping the swatch opens it directly
// (browsers don't reliably open pickers from script, especially on phones).
const customColorInput = document.getElementById("custom-color");

const positionCustomColorInput = () => {
  if (!customColorInput || !canvas.width) return;
  const cssPerCanvasPixel = canvas.clientWidth / canvas.width;
  const toCss = (viewX, viewY) => ({
    x: (viewport.offsetX + viewX * viewport.scale) * cssPerCanvasPixel,
    y: (viewport.offsetY + viewY * viewport.scale) * cssPerCanvasPixel
  });
  const rect = paintSwatchHitRect(PAINTS.indexOf(CUSTOM_PAINT));
  const topLeft = toCss(rect.x, rect.y);
  const bottomRight = toCss(rect.x + rect.width, rect.y + rect.height);
  Object.assign(customColorInput.style, {
    left: `${topLeft.x}px`,
    top: `${topLeft.y}px`,
    width: `${bottomRight.x - topLeft.x}px`,
    height: `${bottomRight.y - topLeft.y}px`
  });
};

// The canvas' CSS size comes from the page layout (which leaves room for the
// touch controls); its pixel size follows it at the device pixel ratio.
const resizeCanvas = () => {
  const dpr = window.devicePixelRatio || 1;
  const cssWidth = canvas.clientWidth || window.innerWidth;
  const cssHeight = canvas.clientHeight || window.innerHeight;
  const width = Math.round(cssWidth * dpr);
  const height = Math.round(cssHeight * dpr);
  // Assigning the size clears the canvas, even to the same value.
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
  const scale = Math.min(canvas.width / VIEW_WIDTH, canvas.height / VIEW_HEIGHT);
  viewport = {
    scale,
    offsetX: (canvas.width - VIEW_WIDTH * scale) * 0.5,
    offsetY: (canvas.height - VIEW_HEIGHT * scale) * 0.5
  };
  positionCustomColorInput();
};
resizeCanvas();
window.addEventListener("resize", resizeCanvas);
window.addEventListener("orientationchange", resizeCanvas);
if (window.ResizeObserver) new ResizeObserver(resizeCanvas).observe(canvas);

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

const clamp = (value, min, max) => Math.max(min, Math.min(max, value));

const isInsideRect = (px, py, rect) =>
  px >= rect.x && px <= rect.x + rect.width && py >= rect.y && py <= rect.y + rect.height;

const randomSleepDuration = () => CFG.catSleepMin + Math.random() * (CFG.catSleepMax - CFG.catSleepMin);

const formatTime = (seconds) => {
  const minutes = String(Math.floor(seconds / 60)).padStart(2, "0");
  const rest = (seconds % 60).toFixed(1).padStart(4, "0");
  return `${minutes}:${rest}`;
};

const isInWindow = (wx, wy) =>
  WINDOWS.some((win) => wx >= win.x && wx < win.x + win.width && wy >= win.y && wy < win.y + win.height);

// Calls fn(wx, wy) for every sampled wall pixel that is not part of a window.
const forEachPaintableSample = (fn) => {
  for (let wy = 0; wy < WALL.height; wy += COVERAGE_SAMPLE_STEP) {
    for (let wx = 0; wx < WALL.width; wx += COVERAGE_SAMPLE_STEP) {
      if (!isInWindow(wx, wy)) fn(wx, wy);
    }
  }
};

const PAINTABLE_SAMPLE_COUNT = (() => {
  let count = 0;
  forEachPaintableSample(() => count++);
  return count;
})();

// ---------------------------------------------------------------------------
// Game state
// ---------------------------------------------------------------------------

const RETRY_BUTTON = { x: 310, y: 274, width: 180, height: 46 };

const bed = { x: WALL.x + WALL.width * 0.75, width: 68 };

const bucket = { x: WALL.x + WALL.width * 0.25 };
const initialBucket = () => ({
  knockedOver: false,
  angle: 0, // tilt while falling over, in radians
  spill: 0 // size of the paint puddle, 0..1
});

const ladder = { width: 36, height: 310 };
const initialLadder = () => ({ x: 400 });

const cat = {};
const initialCat = () => ({
  x: bed.x,
  facing: -1,
  state: CatState.SLEEPING,
  sleepTimer: randomSleepDuration(),
  walkCycle: 0
});

const player = {};
const initialPlayer = () => ({
  x: 150,
  climbHeight: 0, // how far up the ladder Anubis is
  facing: 1, // 1 = right, -1 = left
  facingWall: false, // seen from behind while climbing
  walkCycle: 0,
  state: PlayerState.WALKING,
  paint: MAX_PAINT, // paint left on the brush
  holdingCatFor: 0 // seconds since picking up the cat or standing up again
});

const game = {};
const initialGame = () => ({
  over: false,
  outcome: null, // why the game ended: Outcome.*
  elapsed: 0,
  paintedPercent: 0
});

const Outcome = Object.freeze({
  WON: "won", // the whole wall is painted
  BUCKET: "bucket", // the cat knocked over the bucket
  NIGHT: "night" // the day ended before the wall was finished
});

// Time for animations that keep running whatever the game does (seconds).
let sceneTime = 0;

const keys = {};
// Mouse or finger held on the canvas (only the most recent one is tracked).
const pointer = { down: false, id: null, x: 0, y: 0 };
// Directions held on the on-screen d-pad.
const dpadDirections = { left: false, right: false, up: false, down: false };
const input = {
  touchButtonDown: false,
  wasActing: false // action input state of the previous frame
};

const resetGame = () => {
  Object.assign(game, initialGame());
  Object.assign(bucket, initialBucket());
  Object.assign(ladder, initialLadder());
  Object.assign(cat, initialCat());
  Object.assign(player, initialPlayer());
  pointer.down = false;
  input.touchButtonDown = false;
  input.wasActing = false;
  paintCtx.clearRect(0, 0, WALL.width, WALL.height);
};
resetGame();

// ---------------------------------------------------------------------------
// Paint selection
// ---------------------------------------------------------------------------

const paintSelection = { id: DEFAULT_PAINT_ID };

const currentPaint = () => PAINTS.find((paint) => paint.id === paintSelection.id) ?? PAINTS[0];

// The colour a paint puts on the wall at the given wall-local height.
const paintColorAt = (paint, wallY) => {
  if (!paint.stripes) return paint.color;
  const stripeHeight = WALL.height / paint.stripes.length;
  return paint.stripes[clamp(Math.floor(wallY / stripeHeight), 0, paint.stripes.length - 1)];
};

// The wall-local vertical ranges a paint applies its colours to.
const paintBands = (paint) => {
  if (!paint.stripes) return [{ top: -Infinity, bottom: Infinity, color: paint.color }];
  const stripeHeight = WALL.height / paint.stripes.length;
  return paint.stripes.map((color, i) => ({ top: i * stripeHeight, bottom: (i + 1) * stripeHeight, color }));
};

// The selection is remembered in the browser, if it allows storage.
const storage = (() => {
  try {
    return window.localStorage ?? null;
  } catch {
    return null;
  }
})();

const savePaintSelection = () => {
  try {
    storage?.setItem(PAINT_STORAGE_KEY, JSON.stringify({ id: paintSelection.id, customColor: CUSTOM_PAINT.color }));
  } catch {
    // Storage may be full or disabled; the selection just isn't remembered.
  }
};

const isHexColor = (value) => typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value);

const loadPaintSelection = () => {
  try {
    const saved = JSON.parse(storage?.getItem(PAINT_STORAGE_KEY) ?? "null");
    if (isHexColor(saved?.customColor)) CUSTOM_PAINT.color = saved.customColor;
    if (PAINTS.some((paint) => paint.id === saved?.id)) paintSelection.id = saved.id;
  } catch {
    // Unreadable or invalid saved data: keep the defaults.
  }
  if (customColorInput) customColorInput.value = CUSTOM_PAINT.color;
};
loadPaintSelection();

const selectPaint = (id) => {
  paintSelection.id = id;
  savePaintSelection();
};

const cyclePaint = (step) => {
  const index = PAINTS.indexOf(currentPaint());
  selectPaint(PAINTS[(index + step + PAINTS.length) % PAINTS.length].id);
};

const setCustomColor = (color) => {
  if (!isHexColor(color)) return;
  CUSTOM_PAINT.color = color;
  selectPaint(CUSTOM_PAINT.id);
};

const paintSwatchAt = (x, y) => PAINTS.find((_paint, i) => isInsideRect(x, y, paintSwatchHitRect(i)));

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

const SCROLL_KEYS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"];

window.addEventListener("keydown", (e) => {
  if (SCROLL_KEYS.includes(e.code)) e.preventDefault();
  keys[e.code] = true;
  if (game.over && e.code === "Space") resetGame();
  if (e.code === "KeyC" && !e.repeat) cyclePaint(e.shiftKey ? -1 : 1);
});
window.addEventListener("keyup", (e) => {
  keys[e.code] = false;
});

// Converts a pointer event position to view coordinates.
const toViewCoords = (e) => {
  const rect = canvas.getBoundingClientRect();
  const canvasX = ((e.clientX - rect.left) * canvas.width) / rect.width;
  const canvasY = ((e.clientY - rect.top) * canvas.height) / rect.height;
  return {
    x: (canvasX - viewport.offsetX) / viewport.scale,
    y: (canvasY - viewport.offsetY) / viewport.scale
  };
};

canvas.onpointerdown = (e) => {
  const pos = toViewCoords(e);
  if (game.over) {
    if (isInsideRect(pos.x, pos.y, RETRY_BUTTON)) resetGame();
    return;
  }
  const swatch = paintSwatchAt(pos.x, pos.y);
  if (swatch) {
    // The custom colour swatch is covered by the colour picker element.
    selectPaint(swatch.id);
    return;
  }
  canvas.setPointerCapture(e.pointerId);
  pointer.down = true;
  pointer.id = e.pointerId;
  pointer.x = pos.x;
  pointer.y = pos.y;
};
canvas.onpointermove = (e) => {
  if (pointer.down && e.pointerId === pointer.id && !game.over) {
    const pos = toViewCoords(e);
    pointer.x = pos.x;
    pointer.y = pos.y;
  }
};
canvas.onpointerup = canvas.onpointercancel = (e) => {
  if (e.pointerId === pointer.id) pointer.down = false;
};

if (customColorInput) {
  customColorInput.addEventListener("click", () => selectPaint(CUSTOM_PAINT.id));
  customColorInput.addEventListener("input", () => setCustomColor(customColorInput.value));
}

// On-screen action button (touch devices).
const touchButton = document.getElementById("btn-paint");
const releaseTouchButton = () => {
  input.touchButtonDown = false;
  touchButton?.classList.remove("active");
};
if (touchButton) {
  touchButton.onpointerdown = (e) => {
    e.preventDefault();
    if (game.over) {
      resetGame();
      return;
    }
    touchButton.setPointerCapture(e.pointerId);
    input.touchButtonDown = true;
    touchButton.classList.add("active");
  };
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
    touchButton.addEventListener(type, releaseTouchButton);
  }
}

// On-screen d-pad (touch devices). The direction follows the finger while it
// slides around; holding it between two arrows gives a diagonal.
const dpad = document.getElementById("dpad");
let dpadPointerId = null;

const setDpadDirections = (directions) => {
  Object.assign(dpadDirections, directions);
  dpad?.querySelectorAll(".dpad-arrow").forEach((arrow) => {
    arrow.classList.toggle("active", Boolean(dpadDirections[arrow.dataset.dir]));
  });
};

const releaseDpad = () => {
  dpadPointerId = null;
  setDpadDirections({ left: false, right: false, up: false, down: false });
};

const updateDpadFromPointer = (e) => {
  const rect = dpad.getBoundingClientRect();
  const dx = e.clientX - (rect.left + rect.width / 2);
  const dy = e.clientY - (rect.top + rect.height / 2);
  const deadZone = rect.width * 0.15;
  // A direction counts if it dominates or roughly equals the other axis.
  const horizontal = Math.abs(dx) > deadZone && Math.abs(dx) >= Math.abs(dy) * 0.5;
  const vertical = Math.abs(dy) > deadZone && Math.abs(dy) >= Math.abs(dx) * 0.5;
  setDpadDirections({
    left: horizontal && dx < 0,
    right: horizontal && dx > 0,
    up: vertical && dy < 0,
    down: vertical && dy > 0
  });
};

if (dpad) {
  dpad.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    dpad.setPointerCapture(e.pointerId);
    dpadPointerId = e.pointerId;
    updateDpadFromPointer(e);
  });
  dpad.addEventListener("pointermove", (e) => {
    if (e.pointerId === dpadPointerId) updateDpadFromPointer(e);
  });
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
    dpad.addEventListener(type, (e) => {
      if (e.pointerId === dpadPointerId) releaseDpad();
    });
  }
}

// Keep the browser from zooming, scrolling or opening menus during play.
document.addEventListener("contextmenu", (e) => e.preventDefault());
document.addEventListener("touchmove", (e) => e.preventDefault(), { passive: false });
document.addEventListener("gesturestart", (e) => e.preventDefault());

// Release all inputs when the page loses focus, so nothing stays "held".
const releaseAllInputs = () => {
  for (const code of Object.keys(keys)) keys[code] = false;
  pointer.down = false;
  releaseTouchButton();
  releaseDpad();
};
window.addEventListener("blur", releaseAllInputs);
document.addEventListener("visibilitychange", () => {
  if (document.hidden) releaseAllInputs();
});

// Gamepads (Gamepad API), in the "standard" button layout:
// left stick or d-pad: move and climb; A or right trigger: paint / grab the
// ladder; shoulder buttons: switch paints; A or Start: restart after the end.
const GamepadButton = Object.freeze({
  A: 0,
  LEFT_SHOULDER: 4,
  RIGHT_SHOULDER: 5,
  RIGHT_TRIGGER: 7,
  START: 9,
  DPAD_UP: 12,
  DPAD_DOWN: 13,
  DPAD_LEFT: 14,
  DPAD_RIGHT: 15
});
const GAMEPAD_DEAD_ZONE = 0.35;

const gamepad = {
  left: false,
  right: false,
  up: false,
  down: false,
  action: false,
  pressed: new Set(), // buttons held now, on any connected gamepad
  previous: new Set() // buttons held in the previous frame
};

const connectedGamepads = () => {
  try {
    return [...(navigator.getGamepads?.() ?? [])].filter(Boolean);
  } catch {
    return []; // e.g. blocked by a permissions policy
  }
};

const pollGamepads = () => {
  const pressed = new Set();
  let stickX = 0;
  let stickY = 0;
  for (const pad of connectedGamepads()) {
    pad.buttons.forEach((button, index) => {
      if (button.pressed || button.value > 0.5) pressed.add(index);
    });
    // Use the stick that is pushed furthest, if several gamepads are connected.
    const [x = 0, y = 0] = pad.axes;
    if (Math.abs(x) > Math.abs(stickX)) stickX = x;
    if (Math.abs(y) > Math.abs(stickY)) stickY = y;
  }
  gamepad.previous = gamepad.pressed;
  gamepad.pressed = pressed;
  gamepad.left = stickX < -GAMEPAD_DEAD_ZONE || pressed.has(GamepadButton.DPAD_LEFT);
  gamepad.right = stickX > GAMEPAD_DEAD_ZONE || pressed.has(GamepadButton.DPAD_RIGHT);
  gamepad.up = stickY < -GAMEPAD_DEAD_ZONE || pressed.has(GamepadButton.DPAD_UP);
  gamepad.down = stickY > GAMEPAD_DEAD_ZONE || pressed.has(GamepadButton.DPAD_DOWN);
  gamepad.action = pressed.has(GamepadButton.A) || pressed.has(GamepadButton.RIGHT_TRIGGER);
};

const gamepadButtonPressed = (button) => gamepad.pressed.has(button) && !gamepad.previous.has(button);

// Gamepad buttons that act once per press rather than while held.
const handleGamepadButtons = () => {
  if (gamepadButtonPressed(GamepadButton.LEFT_SHOULDER)) cyclePaint(-1);
  if (gamepadButtonPressed(GamepadButton.RIGHT_SHOULDER)) cyclePaint(1);
  const restart = gamepadButtonPressed(GamepadButton.A) || gamepadButtonPressed(GamepadButton.START);
  if (game.over && restart) resetGame();
};

// "Action" = paint, or grab the ladder when standing next to it.
const isActionHeld = () => Boolean(keys.Space || input.touchButtonDown || pointer.down || gamepad.action);

// Combines keyboard and pointer into one set of controls for this frame.
const readControls = () => {
  const action = isActionHeld();
  const actionPressed = action && !input.wasActing;
  input.wasActing = action;

  const controls = {
    action,
    actionPressed,
    left: keys.KeyA || keys.ArrowLeft || dpadDirections.left || gamepad.left,
    right: keys.KeyD || keys.ArrowRight || dpadDirections.right || gamepad.right,
    up: keys.KeyW || keys.ArrowUp || dpadDirections.up || gamepad.up,
    down: keys.KeyS || keys.ArrowDown || dpadDirections.down || gamepad.down
  };

  // While the pointer is held, Anubis moves towards it.
  if (pointer.down) {
    const dx = pointer.x - player.x;
    const dy = pointer.y - (FLOOR_Y - player.climbHeight - 30);
    if (dx < -14) controls.left = true;
    if (dx > 14) controls.right = true;
    if (dy < -30) controls.up = true;
    if (dy > 30) controls.down = true;
  }
  return controls;
};

// ---------------------------------------------------------------------------
// Update
// ---------------------------------------------------------------------------

const updateBucket = (dt) => {
  if (!bucket.knockedOver) return;
  bucket.angle = Math.max(-Math.PI / 2, bucket.angle - 5.5 * dt);
  if (bucket.angle <= -Math.PI * 0.35) bucket.spill = Math.min(1, bucket.spill + 1.4 * dt);
};

const updateGrabLadder = (controls) => {
  const nearLadder = Math.abs(player.x - (ladder.x + ladder.width / 2)) < 24;
  const pointerOnLadder =
    pointer.down &&
    pointer.x >= ladder.x - 10 &&
    pointer.x <= ladder.x + ladder.width + 10 &&
    Math.abs(pointer.x - player.x) <= 26;

  if (
    player.state === PlayerState.WALKING &&
    controls.actionPressed &&
    nearLadder &&
    (!pointer.down || pointerOnLadder)
  ) {
    player.state = PlayerState.MOVING_LADDER;
    player.facingWall = false;
  } else if (player.state === PlayerState.MOVING_LADDER && !controls.action) {
    player.state = PlayerState.WALKING;
  }
};

const updateWalking = (dt, controls) => {
  player.facingWall = false;
  const speed =
    player.state === PlayerState.CARRYING_CAT ? CFG.playerSpeed * CFG.carrySpeedMult : CFG.playerSpeed;
  const oldX = player.x;
  if (controls.left) {
    player.x -= speed * dt;
    player.facing = -1;
  }
  if (controls.right) {
    player.x += speed * dt;
    player.facing = 1;
  }
  player.x = clamp(player.x, WALL.x + 15, WALL.x + WALL.width - 15);
  player.walkCycle = player.x !== oldX ? player.walkCycle + dt * 13 : 0;

  const onLadder = player.x > ladder.x && player.x < ladder.x + ladder.width;
  if (player.state === PlayerState.WALKING && controls.up && onLadder) {
    player.state = PlayerState.CLIMBING;
    player.facingWall = true;
    player.walkCycle = 0;
    player.x = ladder.x + ladder.width / 2;
  }
};

const updateMovingLadder = (dt, controls) => {
  const step = CFG.playerSpeed * CFG.ladderMoveMult * dt;
  let dx = 0;
  if (controls.left) {
    dx -= step;
    player.facing = -1;
  }
  if (controls.right) {
    dx += step;
    player.facing = 1;
  }
  const newX = clamp(ladder.x + dx, WALL.x, WALL.x + WALL.width - ladder.width);
  player.walkCycle = newX !== ladder.x ? player.walkCycle + dt * 10 : 0;
  player.x += newX - ladder.x;
  ladder.x = newX;
};

const updateClimbing = (dt, controls) => {
  if (controls.up) {
    player.climbHeight += CFG.climbSpeed * dt;
    player.facingWall = true;
  }
  if (controls.down) {
    player.climbHeight -= CFG.climbSpeed * dt;
    player.facingWall = true;
  }
  if (controls.left) {
    player.x -= CFG.climbSideSpeed * dt;
    player.facing = -1;
    player.facingWall = false;
  }
  if (controls.right) {
    player.x += CFG.climbSideSpeed * dt;
    player.facing = 1;
    player.facingWall = false;
  }
  player.x = clamp(player.x, ladder.x - 4, ladder.x + ladder.width + 4);
  player.climbHeight = clamp(player.climbHeight, 0, ladder.height - 5);

  if (player.climbHeight === 0 && controls.down) {
    player.state = PlayerState.WALKING;
    player.facingWall = false;
  }
};

const isMoving = (controls) => controls.left || controls.right || controls.up || controls.down;

// Holding the cat long enough, Anubis sits down to pet it as soon as he stands still.
const updateCarryingCat = (dt, controls) => {
  player.holdingCatFor += dt;
  updateWalking(dt, controls);
  if (player.holdingCatFor >= CFG.petCatAfter && !isMoving(controls)) {
    player.state = PlayerState.PETTING_CAT;
    player.walkCycle = 0;
  }
};

// Any movement makes him stand up again, still holding the cat.
const updatePettingCat = (dt, controls) => {
  if (!isMoving(controls)) return;
  player.state = PlayerState.CARRYING_CAT;
  player.holdingCatFor = 0;
  updateWalking(dt, controls);
};

const updatePlayer = (dt, controls) => {
  updateGrabLadder(controls);
  switch (player.state) {
    case PlayerState.WALKING:
      updateWalking(dt, controls);
      break;
    case PlayerState.CARRYING_CAT:
      updateCarryingCat(dt, controls);
      break;
    case PlayerState.PETTING_CAT:
      updatePettingCat(dt, controls);
      break;
    case PlayerState.MOVING_LADDER:
      updateMovingLadder(dt, controls);
      break;
    case PlayerState.CLIMBING:
      updateClimbing(dt, controls);
      break;
  }
};

const endGame = (outcome) => {
  game.over = true;
  game.outcome = outcome;
  pointer.down = false;
  input.touchButtonDown = false;
};

const knockOverBucket = () => {
  bucket.knockedOver = true;
  endGame(Outcome.BUCKET);
};

const putCatToBed = () => {
  cat.x = bed.x;
  cat.state = CatState.SLEEPING;
  cat.facing = -1;
  cat.sleepTimer = randomSleepDuration();
};

const updateCat = (dt) => {
  switch (cat.state) {
    case CatState.SLEEPING:
      cat.x = bed.x;
      cat.sleepTimer -= dt;
      if (cat.sleepTimer <= 0 && !bucket.knockedOver) {
        cat.state = CatState.WALKING;
        cat.facing = -1;
      }
      break;

    case CatState.WALKING:
      // The cat walks towards the bucket. Anubis can pick it up on the way.
      cat.x -= CFG.catSpeed * dt;
      cat.walkCycle += dt * 12;
      if (player.state === PlayerState.WALKING && Math.abs(player.x - cat.x) < 34) {
        cat.state = CatState.CARRIED;
        player.state = PlayerState.CARRYING_CAT;
        player.holdingCatFor = 0;
      } else if (cat.x <= bucket.x + 20) {
        cat.x = bucket.x + 20;
        knockOverBucket();
      }
      break;

    case CatState.CARRIED:
      cat.x = player.x;
      cat.facing = player.facing;
      if (player.state === PlayerState.CARRYING_CAT && Math.abs(player.x - bed.x) < 38) {
        putCatToBed();
        player.state = PlayerState.WALKING;
      }
      break;
  }
};

const refillBrush = (dt) => {
  const atBucket = Math.abs(player.x - bucket.x) < 38;
  if (!bucket.knockedOver && player.state === PlayerState.WALKING && atBucket && player.paint < MAX_PAINT) {
    player.paint = Math.min(MAX_PAINT, player.paint + CFG.refillRate * dt);
  }
};

const updateCoverage = () => {
  const pixels = paintCtx.getImageData(0, 0, WALL.width, WALL.height).data;
  const required = Math.max(0.01, 1 - CFG.coverageTolerance);
  let coverage = 0;
  forEachPaintableSample((wx, wy) => {
    const alpha = pixels[(wy * WALL.width + wx) * 4 + 3];
    coverage += alpha / 255;
  });
  game.paintedPercent = Math.round((coverage / (PAINTABLE_SAMPLE_COUNT * required)) * 100);
};

// Applies one coat of paint to the given wall-local rectangle, except behind
// the ladder and on the windows.
const applyPaint = (dt, x, y, width, height) => {
  const ladderLeft = ladder.x - WALL.x + CFG.ladderGap;
  const ladderRight = ladder.x + ladder.width - WALL.x - CFG.ladderGap;
  const ladderTop = Math.max(0, WALL.height + 6 - ladder.height);

  paintCtx.save();

  // Clip to everything left of, right of and above the ladder.
  paintCtx.beginPath();
  paintCtx.rect(0, 0, Math.max(0, ladderLeft), WALL.height);
  paintCtx.rect(Math.min(WALL.width, ladderRight), 0, Math.max(0, WALL.width - ladderRight), WALL.height);
  if (ladderTop > 0) paintCtx.rect(ladderLeft, 0, ladderRight - ladderLeft, ladderTop);
  paintCtx.clip();

  // Each band of the current paint (one for a single colour, one per stripe
  // for a flag) gets its own colour.
  paintCtx.globalAlpha = Math.min(0.6, dt * CFG.paintCoatRate);
  for (const band of paintBands(currentPaint())) {
    const top = Math.max(y, band.top);
    const bottom = Math.min(y + height, band.bottom);
    if (bottom <= top) continue;
    paintCtx.fillStyle = band.color;
    paintCtx.fillRect(x, top, width, bottom - top);
  }

  // Erase anything that landed on a window.
  paintCtx.globalCompositeOperation = "destination-out";
  paintCtx.globalAlpha = 1;
  for (const win of WINDOWS) paintCtx.fillRect(win.x, win.y, win.width, win.height);

  paintCtx.restore();
};

// True if any pixel differs: new paint, or a different colour on top of old paint.
const pixelsChanged = (before, after) => {
  for (let i = 0; i < after.length; i++) {
    if (after[i] !== before[i]) return true;
  }
  return false;
};

// Brush position in wall-local coordinates.
const brushPosition = () => {
  const onGround = player.state !== PlayerState.CLIMBING;
  return {
    onGround,
    x: clamp(player.x + player.facing * 20 - WALL.x, 0, WALL.width),
    y: clamp(WALL.height - (onGround ? 56 : 48) - player.climbHeight, 0, WALL.height)
  };
};

const paintWall = (dt) => {
  const canPaint = player.state === PlayerState.WALKING || player.state === PlayerState.CLIMBING;
  if (!canPaint || player.paint <= 0) return;

  const radius = CFG.brushRadius;
  const { onGround, x: brushX, y: brushY } = brushPosition();

  // Affected pixel area. On the ground, the brush reaches down to the floor.
  const x0 = Math.max(0, Math.floor(brushX - radius));
  const x1 = Math.min(WALL.width - 1, Math.ceil(brushX + radius));
  const y0 = Math.max(0, Math.floor(brushY - radius));
  const y1 = Math.min(WALL.height - 1, onGround ? WALL.height - 1 : Math.ceil(brushY + radius));
  const width = x1 - x0 + 1;
  const height = y1 - y0 + 1;
  if (width <= 0 || height <= 0) return;

  const before = paintCtx.getImageData(x0, y0, width, height).data;
  const strokeHeight = onGround ? WALL.height - (brushY - radius) : radius * 2;
  applyPaint(dt, brushX - radius, brushY - radius, radius * 2, strokeHeight);
  const after = paintCtx.getImageData(x0, y0, width, height).data;

  // Only use up paint if the stroke actually changed something.
  if (pixelsChanged(before, after)) {
    player.paint = Math.max(0, player.paint - CFG.paintDrainRate * dt);
    updateCoverage();
    if (game.paintedPercent >= 100) endGame(Outcome.WON);
  }
};

const update = (dt) => {
  sceneTime += dt;
  pollGamepads();
  handleGamepadButtons();
  updateBucket(dt);
  if (game.over) return;

  game.elapsed += dt;
  if (game.elapsed >= CFG.dayLength) {
    endGame(Outcome.NIGHT);
    return;
  }
  const controls = readControls();
  updatePlayer(dt, controls);
  updateCat(dt);
  refillBrush(dt);
  if (controls.action) paintWall(dt);
};

// ---------------------------------------------------------------------------
// Drawing primitives
// ---------------------------------------------------------------------------

const fillCircle = (cx, cy, radius) => {
  ctx.beginPath();
  ctx.arc(cx, cy, radius, 0, FULL_CIRCLE);
  ctx.fill();
};

const ellipsePath = (cx, cy, rx, ry) => {
  ctx.beginPath();
  ctx.ellipse(cx, cy, rx, ry, 0, 0, FULL_CIRCLE);
};

const fillEllipse = (cx, cy, rx, ry) => {
  ellipsePath(cx, cy, rx, ry);
  ctx.fill();
};

const strokeEllipse = (cx, cy, rx, ry) => {
  ellipsePath(cx, cy, rx, ry);
  ctx.stroke();
};

// Fills all given triangles ([[x, y], [x, y], [x, y]]) as one path.
const fillTriangles = (...triangles) => {
  ctx.beginPath();
  for (const [a, b, c] of triangles) {
    ctx.moveTo(...a);
    ctx.lineTo(...b);
    ctx.lineTo(...c);
  }
  ctx.fill();
};

const strokeLine = (x0, y0, x1, y1) => {
  ctx.beginPath();
  ctx.moveTo(x0, y0);
  ctx.lineTo(x1, y1);
  ctx.stroke();
};

// The colour on the bristles: whatever the brush would paint right now.
const brushColor = () => (player.paint > 0 ? paintColorAt(currentPaint(), brushPosition().y) : COLOR.emptyBrush);

// Fill style showing a paint along the line (x0, y0) → (x1, y1): its colour,
// or its stripes as hard-edged gradient bands.
const paintFillStyle = (paint, x0, y0, x1, y1) => {
  if (!paint.stripes) return paint.color;
  const gradient = ctx.createLinearGradient(x0, y0, x1, y1);
  const count = paint.stripes.length;
  paint.stripes.forEach((color, i) => {
    gradient.addColorStop(i / count, color);
    gradient.addColorStop((i + 1) / count, color);
  });
  return gradient;
};

// ---------------------------------------------------------------------------
// Day cycle
// ---------------------------------------------------------------------------

// The day, as a fraction from 0 (before sunrise) to 1 (deep night, game over).
const dayProgress = () => clamp(game.elapsed / CFG.dayLength, 0, 1);

// When the sun and moon cross the sky, as fractions of the day.
const SUN = { rise: 0.05, set: 0.8 };
// The moon climbs slowly: it clears the pyramids in the last part of the night.
const MOON = { rise: 0.84, speed: 1 / 1.2 };

// Sky colours over the day; colours and light are interpolated in between.
// `light` dims the landscape and the room, `stars` is their visibility.
const SKY_KEYFRAMES = [
  { at: 0.0, top: "#0f172a", bottom: "#4c1d95", light: 0.3, stars: 0.8 }, // before dawn
  { at: 0.04, top: "#1e3a8a", bottom: "#fb923c", light: 0.55, stars: 0.3 }, // dawn
  { at: 0.1, top: "#0ea5e9", bottom: "#fde68a", light: 0.9, stars: 0 }, // morning
  { at: 0.2, top: "#38bdf8", bottom: "#bae6fd", light: 1, stars: 0 }, // day
  { at: 0.68, top: "#38bdf8", bottom: "#bae6fd", light: 1, stars: 0 },
  { at: 0.76, top: "#fb923c", bottom: "#fde047", light: 0.8, stars: 0 }, // sunset
  { at: 0.82, top: "#6d28d9", bottom: "#f472b6", light: 0.5, stars: 0.2 }, // dusk
  { at: 0.88, top: "#0b1026", bottom: "#1e1b4b", light: 0.25, stars: 0.9 }, // night
  { at: 1.0, top: "#020617", bottom: "#0f172a", light: 0.2, stars: 1 }
];

const NIGHT_TINT = "#0b1026";

const hexToRgb = (hex) => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));
const rgbToHex = (rgb) => `#${rgb.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;
const mixColors = (from, to, amount) => {
  const a = hexToRgb(from);
  const b = hexToRgb(to);
  return rgbToHex(a.map((v, i) => v + (b[i] - v) * amount));
};

const skyAt = (t) => {
  const next = SKY_KEYFRAMES.findIndex((frame) => frame.at >= t);
  if (next <= 0) return SKY_KEYFRAMES[Math.max(next, 0)];
  const a = SKY_KEYFRAMES[next - 1];
  const b = SKY_KEYFRAMES[next];
  const f = (t - a.at) / (b.at - a.at);
  return {
    top: mixColors(a.top, b.top, f),
    bottom: mixColors(a.bottom, b.bottom, f),
    light: a.light + (b.light - a.light) * f,
    stars: a.stars + (b.stars - a.stars) * f
  };
};

// A landscape colour in the current light.
const lit = (color, light) => mixColors(color, NIGHT_TINT, (1 - light) * 0.85);

// Sun and moon follow the same arc over the panorama behind both windows:
// rising in the left window, passing above the wall, setting in the right one.
const HORIZON_Y = WALL.y + WINDOWS[0].y + WINDOWS[0].height * 0.72;
const SKY_ARC = { fromX: WALL.x + 155, toX: WALL.x + 525, height: 150 };

// Position on the arc for 0 (rising) … 1 (setting), or null below the horizon.
const skyArcPosition = (s) => {
  if (s <= 0 || s >= 1) return null;
  return {
    x: SKY_ARC.fromX + (SKY_ARC.toX - SKY_ARC.fromX) * s,
    y: HORIZON_Y - SKY_ARC.height * Math.sin(Math.PI * s),
    elevation: Math.sin(Math.PI * s)
  };
};

const sunPosition = (t) => skyArcPosition((t - SUN.rise) / (SUN.set - SUN.rise));
const moonPosition = (t) => skyArcPosition((t - MOON.rise) * MOON.speed);

// How the end screen describes the time of day.
const timeOfDayPhrase = (t) => {
  if (t < 0.12) return "at dawn";
  if (t < 0.4) return "in the morning";
  if (t < 0.55) return "around noon";
  if (t < 0.72) return "in the afternoon";
  if (t < 0.8) return "at sunset";
  return "at dusk";
};

// ---------------------------------------------------------------------------
// Drawing: environment
// ---------------------------------------------------------------------------

// ---- The view through the windows -----------------------------------------
// Both windows look out onto one panorama (view coordinates): sky, sun or
// moon, the desert with pyramids, the sphinx and the Nile. Anything outside a
// window is hidden by the wall.

const PANORAMA = { left: WALL.x + 140, right: WALL.x + 540 };
const PANORAMA_WIDTH = PANORAMA.right - PANORAMA.left;
const NILE = { top: HORIZON_Y + 16, bottom: HORIZON_Y + 21 };
const WINDOW_TOP_Y = WALL.y + WINDOWS[0].y;

// Wraps an ever-growing x position around the panorama, for things that move across it.
const wrapAcrossPanorama = (x) => PANORAMA.left + (((x - PANORAMA.left) % PANORAMA_WIDTH) + PANORAMA_WIDTH) % PANORAMA_WIDTH;

// Repeatable "random" numbers for the scenery (leaves Math.random to the game).
const pseudoRandom = (n) => {
  const v = Math.sin(n * 127.1 + 311.7) * 43758.5453;
  return v - Math.floor(v);
};

const STARS = Array.from({ length: 48 }, (_, i) => ({
  x: PANORAMA.left + pseudoRandom(i) * PANORAMA_WIDTH,
  y: WINDOW_TOP_Y + pseudoRandom(i + 100) * (HORIZON_Y - WINDOW_TOP_Y - 8),
  size: 0.7 + pseudoRandom(i + 200) * 0.9,
  phase: pseudoRandom(i + 300) * FULL_CIRCLE
}));

const CLOUDS = [
  { offset: 0, y: WINDOW_TOP_Y + 14, speed: 7, scale: 1 },
  { offset: 150, y: WINDOW_TOP_Y + 30, speed: 4.5, scale: 0.7 },
  { offset: 290, y: WINDOW_TOP_Y + 8, speed: 5.5, scale: 0.85 }
];

const BIRDS = [
  { offset: 40, y: WINDOW_TOP_Y + 24, speed: 38, flap: 9 },
  { offset: 52, y: WINDOW_TOP_Y + 30, speed: 38, flap: 10 },
  { offset: 250, y: WINDOW_TOP_Y + 40, speed: 30, flap: 8 }
];

const drawSkyBackground = (left, top, width, sky) => {
  const gradient = ctx.createLinearGradient(0, top, 0, HORIZON_Y);
  gradient.addColorStop(0, sky.top);
  gradient.addColorStop(1, sky.bottom);
  ctx.fillStyle = gradient;
  ctx.fillRect(left, top, width, HORIZON_Y - top + 1);
};

const drawStars = (visibility) => {
  if (visibility <= 0) return;
  for (const star of STARS) {
    const twinkle = 0.6 + 0.4 * Math.sin(sceneTime * 2.3 + star.phase);
    ctx.fillStyle = `rgba(255,255,255,${(visibility * twinkle).toFixed(3)})`;
    ctx.fillRect(star.x, star.y, star.size, star.size);
  }
};

const drawGlow = (x, y, radius, color, alpha) => {
  const glow = ctx.createRadialGradient(x, y, 0, x, y, radius);
  glow.addColorStop(0, `rgba(${hexToRgb(color).join(",")},${alpha})`);
  glow.addColorStop(1, `rgba(${hexToRgb(color).join(",")},0)`);
  ctx.fillStyle = glow;
  ctx.fillRect(x - radius, y - radius, radius * 2, radius * 2);
};

const drawSun = (sun) => {
  // Low in the sky, the sun turns orange.
  const color = mixColors("#fef08a", "#f97316", (1 - sun.elevation) ** 1.5);
  drawGlow(sun.x, sun.y, 22, color, 0.45);
  ctx.fillStyle = color;
  fillCircle(sun.x, sun.y, 7);
};

const drawMoon = (moon) => {
  drawGlow(moon.x, moon.y, 18, "#e0e7ff", 0.3);
  ctx.fillStyle = "#e5e7eb";
  fillCircle(moon.x, moon.y, 6);
  ctx.fillStyle = "#cbd5e1"; // craters
  fillCircle(moon.x - 2, moon.y - 1.5, 1.4);
  fillCircle(moon.x + 2.2, moon.y + 1.8, 1);
};

const drawClouds = (sky) => {
  ctx.fillStyle = lit("#ffffff", sky.light);
  ctx.globalAlpha = 0.25 + 0.55 * sky.light;
  for (const cloud of CLOUDS) {
    const x = wrapAcrossPanorama(cloud.offset + sceneTime * cloud.speed);
    const k = cloud.scale;
    ctx.beginPath();
    ctx.ellipse(x, cloud.y, 13 * k, 4.5 * k, 0, 0, FULL_CIRCLE);
    ctx.ellipse(x - 8 * k, cloud.y + 1.5 * k, 8 * k, 3.5 * k, 0, 0, FULL_CIRCLE);
    ctx.ellipse(x + 9 * k, cloud.y + 1 * k, 9 * k, 3.5 * k, 0, 0, FULL_CIRCLE);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
};

// Birds fly in daylight only.
const drawBirds = (sky) => {
  if (sky.light < 0.6) return;
  ctx.strokeStyle = "#1f2937";
  ctx.lineWidth = 1.2;
  for (const bird of BIRDS) {
    const x = wrapAcrossPanorama(bird.offset + sceneTime * bird.speed);
    const y = bird.y + Math.sin(sceneTime * 1.1 + bird.offset) * 3;
    const wing = Math.sin(sceneTime * bird.flap) * 2.5;
    ctx.beginPath();
    ctx.moveTo(x - 4, y - wing);
    ctx.lineTo(x, y);
    ctx.lineTo(x + 4, y - wing);
    ctx.stroke();
  }
};

const drawPyramid = (cx, baseY, halfWidth, height, withCapstone, light) => {
  const apex = [cx, baseY - height];
  ctx.fillStyle = lit("#d97706", light); // shaded side
  fillTriangles([apex, [cx - halfWidth, baseY], [cx + 2, baseY]]);
  ctx.fillStyle = lit("#f59e0b", light); // lit side
  fillTriangles([apex, [cx + 2, baseY], [cx + halfWidth, baseY]]);
  if (withCapstone) {
    ctx.fillStyle = lit("#fef3c7", light);
    const capY = baseY - height * 0.72;
    fillTriangles([apex, [cx - halfWidth * 0.28, capY], [cx + halfWidth * 0.28, capY]]);
  }
};

const drawSphinx = (sx, sy, light) => {
  ctx.fillStyle = lit("#b45309", light);
  ctx.fillRect(sx - 16, sy - 8, 22, 8); // body
  ctx.fillRect(sx + 4, sy - 3, 12, 3); // front paws
  fillCircle(sx - 15, sy - 4, 4); // haunch
  ctx.fillStyle = lit("#92400e", light);
  fillTriangles([[sx + 3, sy - 16], [sx - 1, sy - 7], [sx + 9, sy - 7]]); // headdress
  ctx.fillStyle = lit("#d97706", light);
  fillCircle(sx + 6, sy - 12, 3.5); // face
};

const drawPalm = (x, baseY, height, light) => {
  const sway = Math.sin(sceneTime * 1.3 + x) * 1.5;
  const topX = x + 3 + sway;
  const topY = baseY - height;
  ctx.strokeStyle = lit("#78350f", light); // trunk
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(x, baseY);
  ctx.quadraticCurveTo(x - 2, baseY - height / 2, topX, topY);
  ctx.stroke();
  ctx.strokeStyle = lit("#15803d", light); // fronds
  ctx.lineWidth = 2;
  for (let i = 0; i < 6; i++) {
    const angle = Math.PI + (i / 5) * Math.PI + Math.sin(sceneTime * 1.7 + i) * 0.08;
    const tipX = topX + Math.cos(angle) * 13;
    const tipY = topY + Math.sin(angle) * 6 + 5;
    ctx.beginPath();
    ctx.moveTo(topX, topY);
    ctx.quadraticCurveTo((topX + tipX) / 2, topY - 4, tipX, tipY);
    ctx.stroke();
  }
};

// The Nile, with light glittering on the water and a felucca sailing by.
const drawNile = (left, width, sky) => {
  ctx.fillStyle = lit("#0e7490", sky.light);
  ctx.fillRect(left, NILE.top, width, NILE.bottom - NILE.top);
  ctx.fillStyle = `rgba(255,255,255,${(0.15 + 0.35 * sky.light).toFixed(3)})`;
  for (let i = 0; i < 12; i++) {
    const x = wrapAcrossPanorama(i * 37 + sceneTime * 6);
    const y = NILE.top + 1 + (i % 3) * 1.4;
    if (Math.sin(sceneTime * 3 + i) > 0) ctx.fillRect(x, y, 4, 0.8);
  }

  const boatX = wrapAcrossPanorama(260 + sceneTime * 9);
  const waterY = NILE.top + 2;
  const bob = Math.sin(sceneTime * 2) * 0.6;
  ctx.fillStyle = lit("#78350f", sky.light); // hull
  ctx.beginPath();
  ctx.moveTo(boatX - 10, waterY - 2 + bob);
  ctx.lineTo(boatX + 10, waterY - 2 + bob);
  ctx.lineTo(boatX + 6, waterY + 1.5 + bob);
  ctx.lineTo(boatX - 7, waterY + 1.5 + bob);
  ctx.fill();
  ctx.fillStyle = lit("#fef3c7", sky.light); // lateen sail
  fillTriangles([
    [boatX - 1, waterY - 3 + bob],
    [boatX + 9, waterY - 4 + bob],
    [boatX - 4, waterY - 19 + bob]
  ]);
};

// Draws the whole outside scene for the given window (clip it to the window first).
const drawOutsideView = (left, top, width, height) => {
  const t = dayProgress();
  const sky = skyAt(t);
  drawSkyBackground(left, top, width, sky);
  drawStars(sky.stars);
  const sun = sunPosition(t);
  if (sun) drawSun(sun);
  const moon = moonPosition(t);
  if (moon) drawMoon(moon);
  drawClouds(sky);
  drawBirds(sky);

  ctx.fillStyle = lit(COLOR.gold, sky.light); // sand
  ctx.fillRect(left, HORIZON_Y, width, top + height - HORIZON_Y);

  // Giza in the left window, smaller pyramids and the sphinx in the right one.
  drawPyramid(WALL.x + 178, HORIZON_Y + 1, 25, 36, true, sky.light);
  drawPyramid(WALL.x + 216, HORIZON_Y + 2, 29, 44, false, sky.light);
  drawPyramid(WALL.x + 463, HORIZON_Y + 1, 19, 25, false, sky.light);
  drawPyramid(WALL.x + 447, HORIZON_Y + 2, 6, 7, false, sky.light);
  drawPyramid(WALL.x + 456, HORIZON_Y + 2, 6, 7, false, sky.light);
  drawSphinx(WALL.x + 500, HORIZON_Y + 13, sky.light);
  drawPalm(WALL.x + 236, HORIZON_Y + 15, 26, sky.light);
  drawPalm(WALL.x + 520, HORIZON_Y + 15, 22, sky.light);
  drawNile(left, width, sky);
};

// A window with a view of the desert.
const drawWindow = (win) => {
  const left = WALL.x + win.x;
  const top = WALL.y + win.y;

  ctx.save();
  ctx.beginPath();
  ctx.rect(left, top, win.width, win.height);
  ctx.clip();
  drawOutsideView(left, top, win.width, win.height);
  ctx.restore();

  // Frame with cross bars, and the sill.
  ctx.strokeStyle = "#78350f";
  ctx.lineWidth = 3.5;
  ctx.strokeRect(left, top, win.width, win.height);
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.moveTo(left + win.width / 2, top);
  ctx.lineTo(left + win.width / 2, top + win.height);
  ctx.moveTo(left, top + win.height / 2);
  ctx.lineTo(left + win.width, top + win.height / 2);
  ctx.stroke();
  ctx.fillStyle = "#92400e";
  ctx.fillRect(left - 4, top + win.height, win.width + 8, 5);
};

const drawWall = () => {
  ctx.fillStyle = COLOR.wall;
  ctx.fillRect(WALL.x, WALL.y, WALL.width, WALL.height);
  ctx.drawImage(paintLayer, WALL.x, WALL.y);
  WINDOWS.forEach(drawWindow);
};

const drawFloor = () => {
  ctx.fillStyle = "#52525b";
  ctx.fillRect(WALL.x, FLOOR_Y, WALL.width, 45);
  ctx.strokeStyle = "#3f3f46";
  ctx.lineWidth = 1.5;
  strokeLine(WALL.x, FLOOR_Y, WALL.x + WALL.width, FLOOR_Y);
};

const drawBed = () => {
  const halfWidth = bed.width / 2;
  ctx.fillStyle = COLOR.shadow;
  fillEllipse(bed.x, GROUND_Y, halfWidth + 2, 5);
  ctx.fillStyle = "#b91c1c"; // cushion
  fillEllipse(bed.x, GROUND_Y - 7, halfWidth, 10);
  ctx.strokeStyle = COLOR.gold;
  ctx.lineWidth = 1.5;
  strokeEllipse(bed.x, GROUND_Y - 7, halfWidth, 10);
  ctx.fillStyle = "#7f1d1d"; // hollow
  fillEllipse(bed.x, GROUND_Y - 8, halfWidth - 8, 6);
  ctx.fillStyle = COLOR.gold; // tassels
  fillCircle(bed.x - halfWidth - 2, GROUND_Y - 4, 2.5);
  fillCircle(bed.x + halfWidth + 2, GROUND_Y - 4, 2.5);
};

const drawSleepingCat = () => {
  const cx = bed.x - 3;
  const cy = GROUND_Y - 10;

  ctx.strokeStyle = COLOR.fur; // tail curled around the body
  ctx.lineWidth = 3.5;
  ctx.beginPath();
  ctx.arc(cx - 4, cy, 8, Math.PI * 0.2, Math.PI * 1.15);
  ctx.stroke();

  ctx.fillStyle = COLOR.fur;
  ctx.beginPath();
  ctx.ellipse(cx, cy, 11, 6.5, 0, 0, FULL_CIRCLE); // body
  ctx.arc(cx + 9, cy - 2, 5.5, 0, FULL_CIRCLE); // head
  ctx.fill();
  fillTriangles(
    [[cx + 5, cy - 6], [cx + 6, cy - 12], [cx + 10, cy - 7]],
    [[cx + 10, cy - 7], [cx + 13, cy - 12], [cx + 14, cy - 6]]
  );

  ctx.fillStyle = COLOR.gold; // collar
  ctx.fillRect(cx + 4, cy - 1, 3, 4.5);
  ctx.strokeStyle = COLOR.brightGold; // closed eye
  ctx.lineWidth = 1.2;
  ctx.beginPath();
  ctx.arc(cx + 10, cy - 2, 2, 0.1 * Math.PI, 0.9 * Math.PI);
  ctx.stroke();

  // Rising "z Z".
  const t = performance.now() / 700;
  const smallZY = cy - 11 - (t % 1) * 8;
  const bigZY = cy - 18 - ((t + 0.5) % 1) * 8;
  ctx.font = `bold 12px ${FONT}`;
  ctx.strokeStyle = "#000";
  ctx.lineWidth = 2.5;
  ctx.strokeText("z", cx + 15, smallZY);
  ctx.strokeText("Z", cx + 22, bigZY);
  ctx.fillStyle = "#fff";
  ctx.fillText("z", cx + 15, smallZY);
  ctx.fillText("Z", cx + 22, bigZY);
};

const drawLadder = () => {
  // The ladder is lifted a bit while Anubis carries it.
  const lift = player.state === PlayerState.MOVING_LADDER ? 10 : 0;
  const bottom = FLOOR_Y + 6 - lift;
  const top = bottom - ladder.height;
  const right = ladder.x + ladder.width;

  ctx.strokeStyle = "#d97706";
  ctx.lineWidth = 3.5;
  ctx.beginPath();
  ctx.moveTo(ladder.x, bottom);
  ctx.lineTo(ladder.x, top);
  ctx.moveTo(right, bottom);
  ctx.lineTo(right, top);
  ctx.stroke();

  ctx.lineWidth = 2;
  for (let y = bottom - 22; y > top; y -= 24) strokeLine(ladder.x, y, right, y);
};

const drawSpilledPaint = () => {
  if (bucket.spill <= 0) return;
  const width = 68 * bucket.spill;
  const cx = bucket.x - 24 - width * 0.5;
  const rx = width * 0.55;
  ctx.fillStyle = paintFillStyle(currentPaint(), cx - rx, 0, cx + rx, 0);
  fillEllipse(cx, GROUND_Y + 1, rx, 5.5 * bucket.spill);
};

const drawBucket = () => {
  ctx.save();
  // Pivot at the bottom-left corner so it tips over to the left.
  ctx.translate(bucket.x - 14, GROUND_Y);
  ctx.rotate(bucket.angle);

  const metal = ctx.createLinearGradient(0, 0, 28, 0);
  metal.addColorStop(0, "#52525b");
  metal.addColorStop(0.45, "#a1a1aa");
  metal.addColorStop(1, "#52525b");
  ctx.fillStyle = metal;
  ctx.beginPath();
  ctx.moveTo(0, -22);
  ctx.lineTo(2, -2);
  ctx.ellipse(14, -2, 12, 4, 0, Math.PI, 0, true);
  ctx.lineTo(28, -22);
  ctx.closePath();
  ctx.fill();
  ctx.strokeStyle = "#3f3f46";
  ctx.lineWidth = 1.4;
  ctx.stroke();

  ctx.fillStyle = "#3f3f46"; // opening
  fillEllipse(14, -22, 14, 4.5);
  if (!bucket.knockedOver || bucket.spill < 0.6) {
    ctx.fillStyle = paintFillStyle(currentPaint(), 2.5, 0, 25.5, 0);
    fillEllipse(14, -21.5, 11.5, 3.3);
  }
  ctx.strokeStyle = "#d4d4d8"; // rim
  ctx.lineWidth = 1.5;
  strokeEllipse(14, -22, 14, 4.5);
  ctx.strokeStyle = "#a1a1aa"; // handle
  ctx.beginPath();
  ctx.arc(14, -20, 14, Math.PI * 0.08, Math.PI * 0.92);
  ctx.stroke();

  ctx.restore();
};

const drawWalkingCat = () => {
  const stride = Math.sin(cat.walkCycle) * 3;
  ctx.save();
  ctx.translate(cat.x, GROUND_Y);
  ctx.scale(cat.facing, 1);

  ctx.fillStyle = COLOR.shadow;
  fillEllipse(0, 0, 14, 4);

  ctx.fillStyle = COLOR.fur; // legs
  ctx.fillRect(-9 + stride, -8, 3, 8);
  ctx.fillRect(-4 - stride, -8, 3, 8);
  ctx.fillRect(4 + stride, -8, 3, 8);
  ctx.fillRect(8 - stride, -8, 3, 8);

  ctx.strokeStyle = COLOR.fur; // tail
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.moveTo(-10, -12);
  ctx.quadraticCurveTo(-17, -22, -13, -27);
  ctx.stroke();

  ctx.beginPath();
  ctx.ellipse(0, -11, 11, 5.5, 0, 0, FULL_CIRCLE); // body
  ctx.arc(11, -15, 5.5, 0, FULL_CIRCLE); // head
  ctx.fill();
  fillTriangles(
    [[8, -19], [9, -25], [12, -20]],
    [[12, -20], [14, -25], [16, -19]]
  );

  ctx.fillStyle = COLOR.gold; // collar
  ctx.fillRect(6, -15, 3, 7);
  ctx.fillStyle = COLOR.brightGold; // eye
  fillCircle(13, -16, 1.5);

  ctx.restore();
};

// Torches in wall brackets left and right of the wall; they light the room at night.
const TORCHES = [
  { x: WALL.x - 30, y: WALL.y + 170 },
  { x: WALL.x + WALL.width + 30, y: WALL.y + 170 }
];

const torchFlicker = (torch) =>
  0.85 + 0.1 * Math.sin(sceneTime * 13 + torch.x) + 0.05 * Math.sin(sceneTime * 7.3 + torch.x * 0.5);

const drawTorch = (torch) => {
  const { x, y } = torch;
  ctx.fillStyle = "#78350f"; // wooden handle
  ctx.fillRect(x - 2.5, y, 5, 30);
  ctx.fillStyle = COLOR.darkGold; // bracket and bowl
  ctx.fillRect(x - 8, y + 18, 16, 4);
  ctx.beginPath();
  ctx.moveTo(x - 9, y - 2);
  ctx.lineTo(x + 9, y - 2);
  ctx.lineTo(x + 5, y + 6);
  ctx.lineTo(x - 5, y + 6);
  ctx.fill();

  const flicker = torchFlicker(torch);
  const height = 16 * flicker;
  const lean = Math.sin(sceneTime * 5 + torch.x) * 2;
  ctx.fillStyle = "#f97316"; // outer flame
  ctx.beginPath();
  ctx.moveTo(x - 7, y - 2);
  ctx.quadraticCurveTo(x - 6, y - height * 0.6, x + lean, y - height - 4);
  ctx.quadraticCurveTo(x + 6, y - height * 0.6, x + 7, y - 2);
  ctx.fill();
  ctx.fillStyle = COLOR.brightGold; // inner flame
  ctx.beginPath();
  ctx.moveTo(x - 3.5, y - 2);
  ctx.quadraticCurveTo(x - 3, y - height * 0.4, x + lean * 0.6, y - height * 0.7);
  ctx.quadraticCurveTo(x + 3, y - height * 0.4, x + 3.5, y - 2);
  ctx.fill();
};

// The room gets darker with the day, and the torches light it up.
const drawRoomLighting = () => {
  const { light } = skyAt(dayProgress());
  const darkness = (1 - light) * 0.5;
  if (darkness > 0) {
    ctx.fillStyle = `rgba(8,10,30,${darkness.toFixed(3)})`;
    ctx.fillRect(0, WALL.y, VIEW_WIDTH, VIEW_HEIGHT - WALL.y);
  }
  ctx.save();
  ctx.globalCompositeOperation = "lighter";
  for (const torch of TORCHES) {
    const strength = (0.02 + 0.26 * (1 - light)) * torchFlicker(torch);
    drawGlow(torch.x, torch.y - 8, 130, "#fb923c", strength.toFixed(3));
  }
  ctx.restore();
  for (const torch of TORCHES) drawTorch(torch);
};

const drawEnvironment = () => {
  drawWall();
  drawFloor();
  drawBed();
  if (cat.state === CatState.SLEEPING) drawSleepingCat();
  drawLadder();
  drawSpilledPaint();
  drawBucket();
  if (cat.state === CatState.WALKING) drawWalkingCat();
};

// ---------------------------------------------------------------------------
// Drawing: Anubis
// ---------------------------------------------------------------------------

// Anubis climbing, seen from behind, holding on to the ladder rails.
const drawPlayerFromBehind = (baseY) => {
  const sway = Math.sin(player.climbHeight * 0.14) * 3;
  const leftRail = ladder.x - player.x;
  const rightRail = ladder.x + ladder.width - player.x;
  const painting = isActionHeld() && player.paint > 0;
  // The right hand holds the brush: on the rail, or reaching out to paint.
  const brushHandX = painting ? player.facing * 18 : rightRail;
  const brushHandY = painting ? -49 : -56 - sway;

  ctx.save();
  ctx.translate(player.x, baseY);

  ctx.fillStyle = COLOR.fur; // legs
  ctx.fillRect(-9, -22 - sway, 6, 20);
  ctx.fillRect(3, -22 + sway, 6, 20);
  ctx.fillStyle = COLOR.linen; // kilt
  ctx.fillRect(-12, -34, 24, 15);
  ctx.fillStyle = COLOR.gold; // belt
  ctx.fillRect(-12, -35, 24, 4);
  ctx.fillStyle = COLOR.fur; // torso
  ctx.fillRect(-12, -56, 24, 21);
  ctx.fillStyle = COLOR.gold; // collar
  ctx.beginPath();
  ctx.arc(0, -56, 12, 0, Math.PI);
  ctx.fill();

  ctx.strokeStyle = COLOR.fur; // arms
  ctx.lineWidth = 4.5;
  ctx.beginPath();
  ctx.moveTo(-11, -52);
  ctx.lineTo(leftRail, -56 + sway);
  ctx.moveTo(11, -52);
  ctx.lineTo(brushHandX, brushHandY);
  ctx.stroke();
  ctx.fillStyle = COLOR.fur; // hands
  fillCircle(leftRail, -56 + sway, 3.2);
  if (!painting) fillCircle(rightRail, -56 - sway, 3.2);

  // Brush
  ctx.save();
  ctx.translate(brushHandX, brushHandY);
  if (painting && player.facing < 0) ctx.scale(-1, 1);
  ctx.strokeStyle = COLOR.background;
  ctx.lineWidth = 1.5;
  ctx.fillStyle = "#451a03"; // handle
  ctx.fillRect(-2, -3, 11, 5);
  ctx.strokeRect(-2, -3, 11, 5);
  ctx.fillStyle = "#71717a"; // ferrule
  ctx.fillRect(9, -3.5, 4, 6);
  ctx.fillStyle = brushColor(); // bristles
  ctx.fillRect(13, -5, 8, 9);
  ctx.strokeRect(13, -5, 8, 9);
  ctx.restore();

  ctx.fillStyle = COLOR.fur; // ears
  fillTriangles(
    [[-8, -68], [-10, -92], [-2, -70]],
    [[8, -68], [10, -92], [2, -70]]
  );
  ctx.fillStyle = COLOR.darkGold; // inner ears
  fillTriangles(
    [[-6, -70], [-8, -86], [-4, -71]],
    [[6, -70], [8, -86], [4, -71]]
  );
  ctx.fillStyle = COLOR.fur; // head
  fillCircle(0, -64, 9.5);
  ctx.fillStyle = COLOR.gold; // headdress stripes
  ctx.fillRect(-9, -63, 4, 13);
  ctx.fillRect(5, -63, 4, 13);

  ctx.restore();
};

const drawCarriedCat = () => {
  ctx.fillStyle = COLOR.fur;
  ctx.beginPath();
  ctx.ellipse(10, -40, 10, 5.5, 0, 0, FULL_CIRCLE); // body
  ctx.arc(19, -43, 5, 0, FULL_CIRCLE); // head
  ctx.fill();
  ctx.fillRect(5, -36, 3, 6); // dangling legs
  ctx.fillRect(12, -36, 3, 6);

  ctx.strokeStyle = COLOR.fur; // tail
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(1, -40);
  ctx.quadraticCurveTo(-5, -34, -3, -29);
  ctx.stroke();

  fillTriangles(
    [[16, -47], [17, -52], [20, -48]],
    [[20, -48], [22, -52], [23, -47]]
  );
  ctx.fillStyle = COLOR.gold; // collar
  ctx.fillRect(14, -43, 2.5, 6);
  ctx.fillStyle = COLOR.brightGold; // eye
  fillCircle(21, -44, 1.4);
};

const drawHeldBrush = () => {
  ctx.strokeStyle = COLOR.background;
  ctx.lineWidth = 1.5;
  ctx.fillStyle = "#451a03"; // handle
  ctx.fillRect(8, -51, 12, 6);
  ctx.strokeRect(8, -51, 12, 6);
  ctx.fillStyle = "#71717a"; // ferrule
  ctx.fillRect(20, -52, 4, 8);
  ctx.fillStyle = brushColor(); // bristles
  ctx.fillRect(24, -54, 9, 12);
  ctx.strokeRect(24, -54, 9, 12);
};

// Kilt, torso and head in side view, standing on hips at y = -22.
const drawUpperBodyFromSide = () => {
  ctx.fillStyle = COLOR.linen; // kilt
  ctx.fillRect(-11, -34, 22, 16);
  ctx.fillStyle = COLOR.gold; // belt
  ctx.fillRect(-11, -35, 22, 4);
  ctx.fillStyle = COLOR.fur; // torso
  ctx.fillRect(-11, -56, 22, 21);
  ctx.fillStyle = COLOR.gold; // collar
  ctx.beginPath();
  ctx.arc(0, -55, 11, 0, Math.PI);
  ctx.fill();

  ctx.fillStyle = COLOR.fur; // ears
  fillTriangles(
    [[-7, -68], [-9, -92], [-1, -70]],
    [[0, -70], [3, -92], [7, -68]]
  );
  ctx.fillStyle = COLOR.darkGold; // inner ear
  fillTriangles([[1, -71], [3, -86], [5, -70]]);
  ctx.fillStyle = COLOR.fur;
  fillCircle(0, -64, 9); // head
  ctx.fillRect(3, -67, 13, 7); // snout
  ctx.fillStyle = COLOR.gold; // headdress stripe
  ctx.fillRect(-9, -66, 5, 14);
  ctx.fillStyle = COLOR.brightGold; // eye
  fillCircle(3, -66, 2);
};

// The cat lying on Anubis' lap, eyes closed, while he strokes it. A heart now and then.
const drawCatOnLap = () => {
  ctx.fillStyle = COLOR.fur;
  ctx.beginPath();
  ctx.ellipse(8, -24, 12, 5, 0, 0, FULL_CIRCLE); // body
  ctx.arc(20, -27, 5, 0, FULL_CIRCLE); // head
  ctx.fill();
  fillTriangles(
    [[17, -31], [18, -36], [21, -32]],
    [[21, -32], [23, -36], [24, -31]]
  );
  ctx.strokeStyle = COLOR.fur; // tail, swishing slowly
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(-3, -23);
  ctx.quadraticCurveTo(-12, -22 + Math.sin(sceneTime * 1.5) * 3, -10, -15);
  ctx.stroke();
  ctx.fillStyle = COLOR.gold; // collar
  ctx.fillRect(15, -28, 2.5, 6);
  ctx.strokeStyle = COLOR.brightGold; // content, closed eye
  ctx.lineWidth = 1.2;
  ctx.beginPath();
  ctx.arc(22, -28, 1.6, 0.1 * Math.PI, 0.9 * Math.PI);
  ctx.stroke();

  // A heart floats up every two seconds.
  const phase = (sceneTime % 2) / 2;
  ctx.globalAlpha = 1 - phase;
  ctx.fillStyle = "#f472b6";
  const hx = 22;
  const hy = -40 - phase * 18;
  fillCircle(hx - 1.6, hy, 1.9);
  fillCircle(hx + 1.6, hy, 1.9);
  fillTriangles([[hx - 3.4, hy + 0.6], [hx + 3.4, hy + 0.6], [hx, hy + 4.5]]);
  ctx.globalAlpha = 1;
};

// Anubis sitting cross-legged on the floor, petting the cat on his lap.
const drawPlayerPettingCat = (baseY) => {
  ctx.save();
  ctx.translate(player.x, baseY);
  ctx.scale(player.facing, 1);

  ctx.fillStyle = COLOR.fur; // crossed shins
  for (const angle of [0.22, -0.22]) {
    ctx.save();
    ctx.translate(0, -5);
    ctx.rotate(angle);
    ctx.fillRect(-15, -3, 30, 6);
    ctx.restore();
  }

  ctx.translate(0, 14); // sitting: everything above the hips is lower
  drawUpperBodyFromSide();
  drawCatOnLap();

  // The petting arm, stroking along the cat's back.
  const handX = 9 + Math.sin(sceneTime * 3) * 7;
  ctx.strokeStyle = COLOR.fur;
  ctx.lineWidth = 4.5;
  strokeLine(4, -50, handX, -30);
  ctx.fillStyle = COLOR.fur;
  fillCircle(handX, -30, 3.2);

  ctx.restore();
};

// Anubis in side view (local x axis points the way he faces).
const drawPlayerFromSide = (baseY) => {
  const walking = player.state !== PlayerState.CLIMBING && player.walkCycle > 0;
  const legSwing = walking ? Math.sin(player.walkCycle) * 0.45 : 0;
  const bob = walking ? Math.abs(Math.sin(player.walkCycle)) * -2.2 : 0;

  ctx.save();
  ctx.translate(player.x, baseY);
  ctx.scale(player.facing, 1);

  ctx.fillStyle = COLOR.fur;
  if (player.state === PlayerState.CLIMBING) {
    // One leg stretched out to the rung nearest to the ladder side he faces.
    const footX = player.facing > 0 ? ladder.x + 8 : ladder.x + ladder.width - 8;
    const reach = clamp((footX - player.x) * player.facing, -14, 2);
    ctx.strokeStyle = COLOR.fur;
    ctx.lineWidth = 6;
    strokeLine(-4, -22, reach, 0);
    ctx.fillRect(2, -22, 6, 22);
  } else {
    for (const [hipX, angle] of [[-5, -legSwing], [5, legSwing]]) {
      ctx.save();
      ctx.translate(hipX, -22 + bob);
      ctx.rotate(angle);
      ctx.fillRect(-3, 0, 6, 22);
      ctx.restore();
    }
  }

  ctx.translate(0, bob);
  drawUpperBodyFromSide();

  if (player.state === PlayerState.CARRYING_CAT) drawCarriedCat();
  else drawHeldBrush();

  ctx.restore();
};

const drawPlayer = () => {
  const baseY = GROUND_Y - player.climbHeight;
  if (player.climbHeight === 0) {
    ctx.fillStyle = "rgba(0,0,0,0.35)";
    fillEllipse(player.x, baseY, 16, 6);
  }
  if (player.state === PlayerState.CLIMBING && player.facingWall) drawPlayerFromBehind(baseY);
  else if (player.state === PlayerState.PETTING_CAT) drawPlayerPettingCat(baseY);
  else drawPlayerFromSide(baseY);
};

// ---------------------------------------------------------------------------
// Drawing: HUD and game over screen
// ---------------------------------------------------------------------------

const PAINT_BAR = { x: 418, y: 12, width: 140, height: 16 };

const drawHud = () => {
  if (pointer.down && !game.over) {
    ctx.strokeStyle = "rgba(56,189,248,0.5)";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(pointer.x, pointer.y, 12, 0, FULL_CIRCLE);
    ctx.stroke();
  }

  ctx.fillStyle = "#fff";
  ctx.font = `bold 16px ${FONT}`;
  ctx.fillText(`Wall Painted: ${game.paintedPercent}%`, 20, 26);
  ctx.fillText(`Time: ${formatTime(game.elapsed)}`, 192, 26);
  ctx.fillText("Brush Paint:", 318, 26);

  ctx.strokeStyle = "#fff";
  ctx.lineWidth = 2;
  ctx.strokeRect(PAINT_BAR.x, PAINT_BAR.y, PAINT_BAR.width, PAINT_BAR.height);
  const inner = { x: PAINT_BAR.x + 2, y: PAINT_BAR.y + 2, width: PAINT_BAR.width - 4, height: PAINT_BAR.height - 4 };
  ctx.fillStyle =
    player.paint > 20
      ? paintFillStyle(currentPaint(), 0, inner.y, 0, inner.y + inner.height)
      : COLOR.danger;
  ctx.fillRect(inner.x, inner.y, (player.paint * inner.width) / MAX_PAINT, inner.height);

  drawPaintSwatches();
};

const drawPaintSwatches = () => {
  PAINTS.forEach((paint, i) => {
    const rect = paintSwatchRect(i);
    const selected = paint.id === paintSelection.id;
    ctx.fillStyle = paintFillStyle(paint, 0, rect.y, 0, rect.y + rect.height);
    ctx.fillRect(rect.x, rect.y, rect.width, rect.height);

    if (paint.custom) {
      // "+" marks the swatch that opens the colour picker.
      ctx.font = `bold 16px ${FONT}`;
      ctx.textAlign = "center";
      ctx.lineWidth = 3;
      ctx.strokeStyle = "rgba(0,0,0,0.6)";
      ctx.strokeText("+", rect.x + rect.width / 2, rect.y + 15);
      ctx.fillStyle = "#fff";
      ctx.fillText("+", rect.x + rect.width / 2, rect.y + 15);
      ctx.textAlign = "left";
    }

    ctx.strokeStyle = selected ? "#fff" : "rgba(255,255,255,0.35)";
    ctx.lineWidth = selected ? 2.5 : 1;
    ctx.strokeRect(rect.x, rect.y, rect.width, rect.height);
    if (selected) {
      ctx.fillStyle = "#fff"; // marker below the selected swatch
      fillTriangles([
        [rect.x + rect.width / 2, rect.y + rect.height + 3],
        [rect.x + rect.width / 2 - 4, rect.y + rect.height + 8],
        [rect.x + rect.width / 2 + 4, rect.y + rect.height + 8]
      ]);
    }
  });
};

// What the end screen says, depending on how the game ended.
const endScreenText = () => {
  const time = formatTime(game.elapsed);
  switch (game.outcome) {
    case Outcome.WON:
      return {
        title: "WALL PAINTED!",
        color: COLOR.brightGold,
        lines: [`Anubis finished ${timeOfDayPhrase(dayProgress())}, after ${time}.`, "Ra smiles upon your work."],
        button: "Play Again"
      };
    case Outcome.NIGHT:
      return {
        title: "NIGHT HAS FALLEN",
        color: "#a78bfa",
        lines: [
          "Ra's solar barque has sailed into the underworld,",
          `and only ${Math.min(game.paintedPercent, 99)}% of the wall is painted.`
        ],
        button: "Try Again"
      };
    default:
      return {
        title: "GAME OVER",
        color: COLOR.danger,
        lines: [`The cat knocked over your paint bucket! (${time})`],
        button: "Try Again"
      };
  }
};

const drawGameOver = () => {
  const centerX = VIEW_WIDTH / 2;
  const text = endScreenText();
  ctx.fillStyle = "rgba(9,9,11,0.78)";
  ctx.fillRect(0, 0, VIEW_WIDTH, VIEW_HEIGHT);

  ctx.textAlign = "center";
  ctx.fillStyle = text.color;
  ctx.font = `bold 52px ${FONT}`;
  ctx.fillText(text.title, centerX, 214 - (text.lines.length - 1) * 12);
  ctx.fillStyle = COLOR.wall;
  ctx.font = `18px ${FONT}`;
  text.lines.forEach((line, i) => {
    ctx.fillText(line, centerX, 248 - (text.lines.length - 1) * 12 + i * 24);
  });

  const button = RETRY_BUTTON;
  ctx.fillStyle = COLOR.accent;
  ctx.fillRect(button.x, button.y, button.width, button.height);
  ctx.strokeStyle = COLOR.highlight;
  ctx.lineWidth = 2.5;
  ctx.strokeRect(button.x, button.y, button.width, button.height);
  ctx.fillStyle = "#fff";
  ctx.font = `bold 18px ${FONT}`;
  ctx.fillText(text.button, centerX, button.y + 29);
  ctx.textAlign = "left";
};

// ---------------------------------------------------------------------------
// Main loop
// ---------------------------------------------------------------------------

const draw = () => {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = COLOR.background;
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.setTransform(viewport.scale, 0, 0, viewport.scale, viewport.offsetX, viewport.offsetY);
  ctx.lineJoin = "round";

  drawEnvironment();
  drawPlayer();
  drawRoomLighting();
  drawHud();
  if (game.over) drawGameOver();
};

let lastFrameTime = performance.now();

const frame = (now) => {
  // Cap the time step so a background tab does not cause a huge jump.
  update(Math.min(0.05, (now - lastFrameTime) / 1000));
  lastFrameTime = now;
  draw();
  requestAnimationFrame(frame);
};

requestAnimationFrame(frame);

// ---------------------------------------------------------------------------
// Offline support and installing as a web app
// ---------------------------------------------------------------------------

// Service workers need http(s); opening index.html from disk still works without one.
if ("serviceWorker" in navigator && window.location.protocol.startsWith("http")) {
  navigator.serviceWorker.register("sw.js").catch(() => {
    // Without a service worker the game still works, just not offline.
  });
}
