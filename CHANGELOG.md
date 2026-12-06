# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Each version is also published as a
[GitHub release](https://github.com/sivizius/anubis-must-paint-the-wall/releases).

## [Unreleased]

### Added

- Phones vibrate gently when Anubis picks up the cat and when it is back in its bed, and nowhere else (#31).
- Gamepads rumble along, and purr softly at the rhythm of a cat's breathing while Anubis carries or pets the cat
  (#32).
- The screen stays awake during a game, so it doesn't dim while you play with a gamepad (#34).
- The key V switches vibration and rumble off and on; the choice is remembered in the browser.

## [1.1.1] - 2026-12-06

### Fixed

- The page title no longer says "Rust preview".

## [1.1.0] - 2026-12-06

The game is rewritten in Rust and runs as WebAssembly, with the same gameplay, controls and look as v1.0.0. And
Anubis has learnt to pet the cat.

### Added

- After holding the cat for 30 seconds, Anubis sits down cross-legged and pets it. Moving makes him stand up again,
  still holding the cat.
- A debug API for tools (`window.anubis`): reading and setting the game's state, injecting input, stepping time.

### Changed

- The game is now written in Rust and compiled to WebAssembly (see `docs/adr/0001-rust-wasm.md`):
  - `game-core` holds all game logic without any browser dependency, including the paint on the wall, so the
    coverage is tested with `cargo test`;
  - `game-render` draws everything against a small canvas trait, ready for a native desktop version;
  - `game-web` runs the game in the browser: main loop, keyboard, mouse, touch and gamepad input, storage.
  Saved paint choices carry over from v1.0.0.
- The game now needs to be served over HTTP (`make serve` or `nix run`); browsers don't load WebAssembly from
  files opened directly.
- Checks run locally and in parallel (`make ci`); GitHub runs them for releases.
- Release notes join the lines that the changelog wraps.

### Removed

- The JavaScript version (`game.js`) and its tests: the Rust version replaces them. The site's files moved to
  `crates/game-web/www/`; the old preview address `/rust/` sends visitors to the game.

## [1.0.0] - 2026-12-06

The first release: Anubis paints the wall in ancient Egypt, racing against the day while keeping the cat away from
the paint bucket. Plays in the browser on desktop and mobile, with keyboard, mouse, touch or gamepad.

### Added

- A race against the day: the view through the windows shows the day passing, from before sunrise to deep night
  (sun, sunset colours, moon and stars). The game ends at night and is won by painting the whole wall. There is
  no countdown. A day lasts five minutes, measured with an automated player (`tools/playtest.mjs`), which CI uses
  to check that the default stays doable.
- Animated ancient Egyptian scenery: drifting clouds, birds, a felucca on the Nile, swaying palms, twinkling
  stars, and flickering torches that light the room at night.
- Selectable paint: the trans pride flag (the default), single colours, or any custom colour. With the flag,
  the brush picks each stripe's colour by itself. Choose with the swatches in the top right corner, `C`, or the
  gamepad's shoulder buttons; the choice is remembered in the browser.
- Mobile support: on-screen d-pad and Paint button, laid out beside the game in landscape and below it
  in portrait, with multi-touch and safe-area support.
- Gamepad support (Gamepad API): stick or d-pad to move, A or right trigger to paint, shoulder buttons to switch
  paints, A or Start to restart.
- Installable as a web app (manifest, icons, service worker), and playable offline.
- README with a gameplay GIF, plus INSTALL, CONTRIBUTING and SECURITY guides, and a wiki with a player guide,
  background on ancient Egypt, an FAQ and a maintainer handbook, published from `wiki/` by a workflow.
- Test suite using Node's built-in test runner, with a fake browser for running the real game code.
- Nix flake, `default.nix` and `shell.nix`; Makefile; EditorConfig.
- Pre-commit hooks via git-hooks.nix: syntax checks, linting (Biome, actionlint, markdownlint, nixfmt,
  deadnix, statix, editorconfig-checker), gitleaks, and British English checks for documentation and
  commit messages.
- GitHub Actions: CI, deployment to GitHub Pages (including the gameplay GIF, which is recorded there instead of
  being kept in git), releases from version tags, and wiki publishing; Dependabot; issue and pull request
  templates.
- EUPL-1.2 licence.

### Changed

- Rewrote `game.js` for readability: descriptive names, named states and constants, small functions.
- Painting over a different colour now uses up paint; only repainting the same colour is free.
- All text is in British English.
- Security problems are handled in the open: report them in a public issue and/or on the Fediverse.

### Fixed

- There were two suns: each window drew its own. Both windows now look out onto one landscape with one sun.
- The canvas no longer flickers blank for a frame when the page starts or the layout is re-measured.

[Unreleased]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.1...HEAD
[1.1.1]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/sivizius/anubis-must-paint-the-wall/releases/tag/v1.0.0
