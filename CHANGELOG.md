# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Selectable paint: the trans pride flag (the default), single colours, or any custom colour. With the flag,
  the brush picks each stripe's colour by itself. Choose with the swatches in the top right corner or with `C`;
  the choice is remembered in the browser.
- Mobile support: on-screen d-pad and Paint button, laid out beside the game in landscape and below it
  in portrait, with multi-touch and safe-area support.
- README with a gameplay GIF, plus INSTALL, CONTRIBUTING and SECURITY guides.
- Test suite using Node's built-in test runner, with a fake browser for running the real game code.
- `tools/record-gameplay.mjs` and `make gif` to re-record the gameplay GIF.
- Nix flake, `default.nix` and `shell.nix`; Makefile; EditorConfig.
- GitHub Actions for CI and deployment to GitHub Pages; Dependabot; issue and pull request templates.
- EUPL-1.2 licence.
- Installable as a web app (manifest, icons, service worker), and playable offline.
- A race against the day: the view through the windows shows the day passing, from before sunrise to deep night
  (sun, sunset colours, moon and stars). The game ends at night and is won by painting the whole wall. There is
  no countdown. A day lasts five minutes, measured with an automated player (`tools/playtest.mjs`), which CI uses
  to check that the default stays doable.
- Animated ancient Egyptian scenery: drifting clouds, birds, a felucca on the Nile, swaying palms, twinkling
  stars, and flickering torches that light the room at night.
- Gamepad support (Gamepad API): stick or d-pad to move, A or right trigger to paint, shoulder buttons to switch
  paints, A or Start to restart.
- A wiki with a player guide, background on ancient Egypt, an FAQ and a maintainer handbook, published from
  `wiki/` by a workflow.
- Pre-commit hooks via git-hooks.nix: syntax checks, linting (Biome, actionlint, markdownlint, nixfmt,
  deadnix, statix, editorconfig-checker), gitleaks, and British English checks for documentation and
  commit messages.

### Changed

- Rewrote `game.js` for readability: descriptive names, named states and constants, small functions.
- Painting over a different colour now uses up paint; only repainting the same colour is free.
- All text is in British English.

### Fixed

- There were two suns: each window drew its own. Both windows now look out onto one landscape with one sun.
- The canvas no longer flickers blank for a frame when the page starts or the layout is re-measured.
