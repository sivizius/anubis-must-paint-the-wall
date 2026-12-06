# Maintainer handbook

How the project fits together. For setting up and the coding guidelines, see
[CONTRIBUTING.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/CONTRIBUTING.md).

## The game

Everything is in `game.js`, in sections from top to bottom:

| Section          | What it does                                                                        |
| ---------------- | ----------------------------------------------------------------------------------- |
| Configuration    | `CFG` (tuning values, including `dayLength`), colours, paints, layout constants     |
| Canvas setup     | Scaling the 800 × 450 view to the screen; the custom colour picker's position       |
| Game state       | Player, ladder, cat, bucket, game; `resetGame()`                                    |
| Paint selection  | Paints, stripes, remembering the choice                                             |
| Input            | Keyboard, pointer, touch controls, gamepads → one set of controls per frame         |
| Update           | Player states, the cat, painting and coverage, the end of the game                  |
| Day cycle        | Sky colours, sun and moon positions as a function of the time of day                |
| Drawing          | The window view, the room, Anubis, the on-screen stats and the end screens          |
| Main loop        | `update()` then `draw()` on every animation frame                                   |

`index.html` and `style.css` hold the page layout and the touch controls; `manifest.webmanifest`, `sw.js` and
`icons/` make it an installable web app that works offline.

## Tests and tools

- `test/`: Node's built-in test runner. `test/harness.mjs` runs the real `game.js` in a VM with a fake browser,
  simulated time, seeded randomness, and fake gamepads.
- `tools/browser.mjs`: drives headless Chromium over the DevTools protocol, with time that only moves when told to.
- `tools/record-gameplay.mjs` (`make gif`): records the README's GIF from a scripted demo.
- `tools/playtest.mjs` (`make playtest`): an automated player. Without `--check` it measures how long a game
  takes; with it, it fails unless every game is won before nightfall.
- `tools/game-driver.mjs`: one interface for the tools to either version, the JavaScript one (its globals) or the
  Rust one (`window.anubis`, served over HTTP). The GIF recorder and the playtest take `--version js|rust`.
- `tools/parity.mjs` (`make parity`): plays the same scenarios on both versions and compares the gameplay after
  every frame: states, outcomes and the order of events exactly, positions, paint and coverage within documented
  tolerances. `make playtest-rust` runs the playtest's check on the Rust version. Both build the Rust version
  with `nix build .#wasm` first.

## Checks

- **Pre-commit hooks** (git-hooks.nix, installed by `nix develop`): syntax, linting, gitleaks, British English.
- **`make ci`** runs every check locally before merging: `nix flake check` (every hook, the JavaScript tests, the
  Rust build with fmt, clippy, tests and the size budget), the classic `nix-build`, `cargo deny`, and the GIF,
  and the playtest on both versions in headless Chromium. `make parity` (on demand) compares both versions.
- **CI on GitHub** (`.github/workflows/ci.yml`) runs the same checks, but only for releases (the release workflow
  calls it before publishing anything) and when started by hand, so day-to-day work never waits for it.
- `main` is protected: changes arrive through pull requests, no force pushes. The deployment to GitHub Pages still
  runs after every merge.

## Deployment

Every push to `main` runs `.github/workflows/pages.yml`: tests, `make dist`, `make gif`, then publishes `dist/` to
GitHub Pages. The README loads the GIF from there.

## Releases

1. In `CHANGELOG.md`, move the *Unreleased* entries into a section for the new version.
2. Set the version in `package.json` and `nix/package.nix`, and merge that.
3. Push a tag `vX.Y.Z` on `main`.
4. The release workflow builds the site archive and creates the GitHub release with notes from `CHANGELOG.md`.

## This wiki

The pages live in `wiki/` in the repository. `.github/workflows/wiki.yml` copies them to the GitHub wiki whenever
they change on `main`, so edit them through pull requests.
