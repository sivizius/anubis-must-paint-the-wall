# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Mobile support: on-screen d-pad and Paint button, laid out beside the game in landscape and below it
  in portrait, with multi-touch and safe-area support.
- README with a gameplay GIF, plus INSTALL, CONTRIBUTING and SECURITY guides.
- Test suite using Node's built-in test runner, with a fake browser for running the real game code.
- `tools/record-gameplay.mjs` and `make gif` to re-record the gameplay GIF.
- Nix flake, `default.nix` and `shell.nix`; Makefile; EditorConfig.
- GitHub Actions for CI and deployment to GitHub Pages; Dependabot; issue and pull request templates.
- EUPL-1.2 licence.

### Changed

- Rewrote `game.js` for readability: descriptive names, named states and constants, small functions.

### Fixed

- The canvas no longer flickers blank for a frame when the page starts or the layout is re-measured.
