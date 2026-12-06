# Maintainer handbook

How the project fits together. For setting up and the coding guidelines, see
[CONTRIBUTING.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/CONTRIBUTING.md).

## The game

The game is written in Rust and compiled to WebAssembly, in three crates (see
[ADR 0001](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/docs/adr/0001-rust-wasm.md)):

- **`game-core`:** all game logic, without any browser dependency: configuration, layout, paints, the paint on
  the wall and its coverage, player, ladder, cat, the day cycle, outcomes, input mapping and events.
- **`game-render`:** all drawing, written once against a small `Canvas` trait: the room, the view through the
  windows, Anubis, the cats, the HUD, the buttons in the left margin, the end screens and the credits.
- **`game-web`:** the browser layer: the main loop (fixed 1/60 s steps), keyboard, pointer, touch and gamepad
  input, storage, the `Canvas` trait on the 2D canvas, sound (`audio/`, on the Web Audio API) and the debug API
  `window.anubis` (`anubis.audio()` tells which sounds started).

The recordings in `assets/audio/` and the transcribed melodies in `assets/music/` are copied into the site's
`audio/` and `music/`. Every file needs an entry in `CREDITS.md` (a test checks it) and a line in the service
worker's list, so the game has its sound offline.

`crates/game-web/www/` holds the page, the styles with the touch controls, the web app manifest, the service
worker (offline play) and the icons. `nix build` (or `make site`) builds the site, including the size check of the
`.wasm`; `nix flake check` also runs `cargo fmt`, `cargo clippy` and the Rust tests, each as its own derivation.
`nix/rust.nix` builds the Rust dependencies once, as separate cached derivations (with crane), so a change to
our code only rebuilds our crates.

## Tests and tools

- **Rust tests** (`cargo test`, `make rust-test`): unit tests next to the code, gameplay tests in
  `crates/game-core/tests/`, and drawing tests with a recording mock canvas in `game-render`.
- `test/`: Node tests of the site's files (references, manifest, service worker) and of the release tooling.
- `tools/browser.mjs`: drives headless Chromium over the DevTools protocol, with time that only moves when told to.
- `tools/game-driver.mjs`: serves the built game over HTTP and drives it through its debug API.
- `crates/gameplay-recorder` (`make gameplay`): records the README's gameplay animation from a scripted demo, in
  Rust: each frame drawn on tiny-skia, encoded as animated, lossless WebP (30 fps, 640 × 360) with `image-webp`,
  storing only what changed between frames. `make demo-check` only plays the demo; its tests do that too.
- `make coverage`: the Rust tests' line coverage, with `cargo llvm-cov`; an HTML report in
  `target/coverage/html`, and a summary per crate. It fails below `COVERAGE_MIN` in the `Makefile`; raise that
  whenever the coverage improves, never lower it. CONTRIBUTING.md lists what isn't measured (the browser glue).
- `tools/coverage.mjs`: the summary per crate (Markdown) and the README's coverage badge.
- `tools/playtest.mjs` (`make playtest`): an automated player. Without `--check` it measures how long a game
  takes; with it, it fails unless every game is won before nightfall.

## Checks

- **Pre-commit hooks** (git-hooks.nix, installed by `nix develop`): syntax, linting, gitleaks, British English.
- **`make ci`** runs every check locally before merging, all at once: `nix flake check` (every hook, and the game's
  build with fmt, clippy, tests and the size budget), the classic `nix-build`, `cargo deny`, the tests of the
  tools, the code coverage and its threshold, and the playtest in headless Chromium.
- **CI on GitHub** (`.github/workflows/ci.yml`) runs the same checks, but only for releases (the release workflow
  calls it before publishing anything) and when started by hand, so day-to-day work never waits for it. Its
  coverage job puts the coverage per crate into the job summary and keeps the report as an artefact.
- `main` is protected: changes arrive through pull requests, no force pushes. The deployment to GitHub Pages still
  runs after every merge.

## Deployment

Every push to `main` runs `.github/workflows/pages.yml`: tests, `make dist`, `make gameplay`, `make coverage`, then
publishes `dist/` to GitHub Pages, with the coverage report at `/coverage/` and its badge at
`/coverage/badge.json` (in the shields.io endpoint format). The README loads the gameplay animation
(`gameplay.webp`) and the badge from there. The deployment only publishes the coverage; its threshold is enforced
by `make ci` and the release CI, so a drop never stops the game from being deployed.

## Releases

1. In `CHANGELOG.md`, move the *Unreleased* entries into a section for the new version.
2. Set the version in `package.json` and `Cargo.toml` (then `cargo update --workspace`), and merge that.
3. Push a tag `vX.Y.Z` on `main`.
4. The release workflow builds the site archive and the gameplay animation, and creates the GitHub release
    with notes from `CHANGELOG.md`.

## This wiki

The pages live in `wiki/` in the repository. `.github/workflows/wiki.yml` copies them to the GitHub wiki whenever
they change on `main`, so edit them through pull requests.
