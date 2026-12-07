# ADR 0001: Rewrite the game in Rust, compiled to WebAssembly

- **Status:** accepted; implemented in v1.1.0. After the switch-over, the JavaScript version and the parity
  check were removed, and the site's files moved to `crates/game-web/www/`.
- **Date:** 2026-12-06
- **Issues:** #41 (this decision), plan in #46

## Context

v1.0.0 is a single `game.js` of about 2,000 lines. For v1.1.0 the game is rewritten in Rust and compiled to
WebAssembly (WASM), with the same gameplay, controls and look. Later releases add audio (v1.2.0) and haptics and other
browser APIs (v1.3.0), so the new structure has to make those easy to attach.

The project's rules stay: the published site is plain static files that need nothing installed, the build is
reproducible through Nix, and everything is tested in CI.

## Decisions

### 1. Three crates in one Cargo workspace

```text
Cargo.toml                 workspace
crates/game-core/          all game logic and state; no browser dependency
crates/game-render/        all drawing, against a small 2D canvas trait; no browser dependency
crates/game-web/           the browser layer, compiled to wasm32-unknown-unknown
crates/game-web/www/       index.html of the WASM version
```

(Amended: `game-render` was added so that the game can also become a desktop application, see 3.)

- **`game-core`** contains everything that decides what happens: player, ladder, cat, bucket, paint, coverage, the
  day cycle, outcomes, paint selection, and the input mapping that does not need the browser (such as walking
  towards the pointer). It has no dependencies on `web-sys`, `js-sys` or `wasm-bindgen`, so it is tested with plain
  `cargo test`. It must not use floating point functions whose results differ between platforms more than the
  parity check tolerates (see 6).
- **`game-web`** is thin: the main loop (`requestAnimationFrame`), reading the keyboard, pointer, touch controls and
  gamepads into an `Input`, drawing the core's state on the 2D canvas, storage (`localStorage`), and later audio
  and haptics. It is a `cdylib` built with `wasm-bindgen` and `web-sys`.

### 2. The core's interface

The core is driven by input and time, and reports what happened as events:

```rust
pub struct Game { /* all state; read-only getters for drawing */ }

impl Game {
    pub fn new(seed: u64) -> Self;
    pub fn reset(&mut self);
    /// Advances the game; returns the events of this step.
    pub fn update(&mut self, dt: f64, input: &Input) -> &[Event];
    pub fn select_paint(&mut self, id: PaintId);
    pub fn cycle_paint(&mut self, step: i32);
    pub fn set_custom_colour(&mut self, colour: Rgb);
}

pub struct Input {
    pub left: bool, pub right: bool, pub up: bool, pub down: bool,
    pub action: bool,
    /// Pointer held on the canvas, in view coordinates (Anubis walks towards it).
    pub pointer: Option<(f64, f64)>,
}

pub enum Event {
    CatWokeUp, CatPickedUp, CatInBed, PettingStarted, PettingStopped,
    BucketKnockedOver, LadderGrabbed, LadderReleased, ClimbingStarted, ClimbingStopped,
    GameOver(Outcome), // …extended as needed
}
```

Events are not needed for v1.1.0 itself, but they are where v1.2.0 attaches sounds (cat meows, purring, fanfares)
and v1.3.0 attaches vibration and gamepad rumble, without the core knowing about either.

Names follow the code base's British English in prose; identifiers may use either spelling, but each concept uses
one name throughout (`colour` in Rust, as Rust has no web API spelling to follow).

### 3. Drawing once, against a canvas trait

All drawing code lives in `game-render`, written once against a small `Canvas` trait that mirrors the subset of the
2D canvas API the game uses: paths (move, line, quadratic curve, arc, ellipse, rect, close), fill and stroke with
colours and linear or radial gradients, line width and joins, clipping, transforms (translate, rotate, scale),
save and restore, global alpha, the "lighter" composite mode, text, and drawing an RGBA image (the paint layer).

- **v1.1.0:** `game-web` implements the trait on `web-sys`'s `CanvasRenderingContext2d`. This is as much work as
  porting the drawing directly, but keeps the drawing independent of the browser. No game engine and no WebGL: the
  game is small, its look is made of canvas paths, and a 1:1 port keeps the look identical and the WASM small.
- **v2.0.0** (implemented, see [ADR 0002](0002-native-desktop.md)): a native backend on
  [tiny-skia](https://github.com/linebender/tiny-skia), a pure-Rust 2D renderer with anti-aliasing and gradients,
  running on the CPU. At 800 × 450 view units, CPU rendering at 60 fps is cheap on any current computer, so no GPU
  is needed; a GPU backend (wgpu or vello) could follow behind the same trait. A `game-desktop` crate adds windows
  (`winit`, `softbuffer`), gamepads (`gilrs`) and later audio, and is released as executables for Linux, Windows
  and macOS. The tiny-skia backend also allows screenshot tests in plain `cargo test`.

Text is the one part that differs between backends: the browser uses its system font, a native backend needs an
embedded font under a licence compatible with the EUPL-1.2.

### 4. The paint layer lives in the core

Today the paint is drawn on an off-screen canvas and read back with `getImageData` for the coverage, which is the
slowest call per frame and impossible to test without a browser. In the rewrite, the core owns the paint layer as an
RGBA buffer of the wall's size (680 × 350), paints strokes into it (same coat strength per frame, clipping out the
ladder and the windows, one colour per stripe of the trans pride flag), computes the coverage from it, and detects
whether a stroke changed anything. `game-web` uploads the buffer to the canvas with `putImageData` (only when it
changed) and draws it with `drawImage`.

Blending is straight (non-premultiplied) alpha, rounded to 8 bits like the canvas. Small differences from the
browser's compositing are acceptable; the coverage reached by the same strokes must match the JavaScript version
within one percentage point.

### 5. Determinism

- **Fixed time step:** `game-web` accumulates real time and calls `update` with steps of exactly 1/60 s (at most
  a few per frame, so a background tab does not cause a jump).
- **Seeded randomness:** the core has its own small random number generator (e.g. PCG32 or SplitMix64), seeded by
  `Game::new(seed)`. The browser seeds it from `crypto.getRandomValues`; tests and tools pass fixed seeds.

### 6. A debug API for the browser tools, and a parity check

`game-web` exports a small debug API to JavaScript as `window.anubis` (state as plain objects, setting state for
tests, injecting input, stepping frames). The GIF recorder and the playtest use it, so they work with both versions
during the rewrite. A **parity check** plays the same scripted input on both versions and compares the state frame by
frame: positions and states must match (with a small tolerance for floating point), coverage within one percentage
point. The random cat timers are set explicitly for the check, as both versions use different random number
generators.

### 7. Toolchain and build, from nixpkgs only

nixpkgs' `rustc` supports `wasm32-unknown-unknown` directly, so no Rust overlay is needed. The flake provides
`rustc`, `cargo`, `clippy`, `rustfmt`, `lld`, `wasm-bindgen-cli` and `binaryen` (`wasm-opt`). The `wasm-bindgen`
crate is pinned with `=` to exactly the version of `wasm-bindgen-cli` in the pinned nixpkgs, because the two must
match. Dependencies are vendored from `Cargo.lock` for the sandboxed Nix build.

`nix build .#wasm` produces the static WASM site; its build runs `cargo fmt --check`, `cargo clippy -D warnings` and
`cargo test`. `cargo-deny` checks in CI that every dependency's licence is compatible with the EUPL-1.2.

### 8. Keep the JavaScript version until parity

Both versions are built side by side. GitHub Pages keeps serving the JavaScript version at the root and publishes
the WASM version as a preview at `/rust/`. Only when the parity check passes does the WASM version replace the
JavaScript one (#23).

### 9. Size budget

The `.wasm` must stay under 300 KB after `wasm-opt -Oz`; CI checks this.

## Consequences

- Contributors need the Rust toolchain for the game itself (provided by `nix develop`); players still need nothing.
  CONTRIBUTING.md's rule becomes "no build step *for players*".
- The WASM version cannot be opened from disk (`file://`): browsers don't load WASM from there. `make serve` and the
  Nix app serve it locally.
- Most tests move from the JavaScript harness to `cargo test`; browser checks (GIF, playtest, parity, screenshots)
  stay in JavaScript, driving the debug API.
