# Contributing

Thanks for wanting to help Anubis paint the wall! Bug reports, ideas and pull requests are all welcome.

## Reporting bugs and suggesting features

Please use the [issue templates](https://github.com/sivizius/anubis-must-paint-the-wall/issues/new/choose).
For bugs, mention your browser and device (or, for the desktop app, your operating system and its version) and
whether you played with keyboard, mouse, touch or a gamepad.

Security problems go into public issues too, with the *Security problem* template; see [SECURITY.md](SECURITY.md).

## Setting up

You need Node.js 22 or newer for the tests, and nothing else. With Nix, `nix develop` (or `nix-shell`)
gives you everything, including Chromium for the playtest.

```sh
make dev      # rebuild on every change (about 0.5 s) and play on http://localhost:8001
make serve    # play your local version on http://localhost:8000
make check    # syntax check and tests; run this before every pull request
```

See [INSTALL.md](INSTALL.md) for more ways to run the game.

### Working in several checkouts

A new git worktree (for example of a sub-agent) starts with an empty `target/`, and its first build compiles every
dependency again. `make seed-target` copies the `target/` of the main checkout instead (or `SEED=dir`); afterwards
only our own crates rebuild. `make warm-target` in the main checkout prepares it for all build profiles.

### Pre-commit hooks

`nix develop` installs pre-commit hooks (via [git-hooks.nix](https://github.com/cachix/git-hooks.nix)) that run
on every commit:

- **syntax checks:** `node --check`, JSON, YAML, merge conflict markers
- **linting:** [Biome](https://biomejs.dev/) for JavaScript, CSS and JSON (configured in `biome.json`),
  actionlint, markdownlint, nixfmt, deadnix, statix and editorconfig-checker
- **secrets:** [gitleaks](https://github.com/gitleaks/gitleaks) scans the staged changes
- **British English:** [typos](https://github.com/crate-ci/typos) checks the documentation and commit messages
- **hygiene:** final newlines, trailing whitespace, line endings, large files

Run them on everything with `pre-commit run --all-files`. `make ci` runs them as well (`nix flake check`).

## Project layout

| Path                         | What it is                                                               |
| ---------------------------- | ------------------------------------------------------------------------ |
| `crates/game-core/`          | All game logic, without any browser dependency; tested with `cargo test` |
| `crates/game-render/`        | All drawing, against a small `Canvas` trait                              |
| `crates/game-render-skia/`   | The `Canvas` on tiny-skia, for the native version; screenshot tests      |
| `crates/game-render-gpu/`    | The `Canvas` on vello and wgpu, on the GPU (see `docs/gpu-rendering.md`) |
| `crates/game-web/`           | The browser layer: main loop, input, storage, the debug API              |
| `crates/game-desktop/`       | The native desktop app: window, input, gamepads, rumble, settings        |
| `crates/game-web/www/`       | The page, styles, web app manifest, service worker and icons             |
| `crates/game-audio/`         | What sounds when (melodies, arrangement, cues, purr), for every platform |
| `crates/game-audio-native/`  | Plays it natively: a synthesiser and the recordings, through `cpal`      |
| `crates/game-web/src/audio/` | Plays it in the browser, with Web Audio                                  |
| `crates/gameplay-recorder/`  | Records the README's gameplay animation (animated WebP) from a demo      |
| `assets/`                    | Recordings and transcribed melodies; every file is listed in CREDITS.md  |
| `docs/adr/`                  | Architecture decision records                                            |
| `test/`                      | Tests of the site and the release tooling (Node's test runner)           |
| `tools/playtest.mjs`         | Automated player; checks that a day is long enough to finish             |
| `tools/game-driver.mjs`      | Drives the game for the tools, through its debug API                     |
| `tools/coverage.mjs`         | Summarises the code coverage per crate, and writes the coverage badge    |
| `tools/package-desktop.sh`   | Packs a desktop build into its release archive (Linux, Windows, macOS)   |
| `tools/windows-icon.py`      | Packs PNG images into the Windows icon of the desktop app (`icon.ico`)   |
| `about.toml`                 | Which crates' licences `make third-party-licences` lists, and how        |
| `flake.nix`, `nix/`, `*.nix` | Nix packaging, the build of the site, and the development shell          |
| `.github/`                   | CI, GitHub Pages deployment, releases and issue/PR templates             |
| `wiki/`                      | The GitHub wiki; published by a workflow, so edit it here                |

## Guidelines

- **No build step for players.** The published game is plain static files that need nothing installed, and the
  desktop app is a single program that needs nothing beside it. Building them is Nix's and CI's job (see
  [ADR 0001](docs/adr/0001-rust-wasm.md) and [ADR 0002](docs/adr/0002-native-desktop.md)). Dependencies must have
  licences compatible with the EUPL-1.2 (`cargo deny check`), and the `.wasm` must stay within its size budget.
- **Readable code.** Use descriptive names, small functions, and named constants for numbers that mean
  something. Tuning values go into `Config` in `crates/game-core/src/config.rs`.
- **Style:** `cargo fmt` and `cargo clippy` (warnings are errors) for Rust; for the JavaScript tools, 2 spaces,
  double quotes, semicolons, `const` by default. `.editorconfig` covers the basics.
- **British English** for all text: documentation, in-game text, comments, commit messages and pull requests
  (colour, licence, behaviour, centre). Identifiers and web APIs keep their own spelling (`color`, `center`).
- **Desktop and mobile.** Check that changes to controls or layout work with keyboard, mouse and touch,
  in landscape and portrait, and in both the browser (`game-web`) and the desktop app (`game-desktop`), which map
  the input each on their own.
- **Difficulty:** `make ci` runs `make playtest`: an automated player must finish the wall before nightfall. If a
  change makes that fail, the game got harder; adjust the day length (measure with `node tools/playtest.mjs`).
- **Tests:** add or update Rust tests for gameplay and drawing changes: unit tests next to the code, gameplay
  tests in `crates/game-core/tests/`. `cargo test` (or `make rust-test`) runs them quickly. The screenshot tests in
  `crates/game-render-skia/tests/` compare whole frames with reference images; after an intended change to the
  drawing, look at the new frames and regenerate the references with
  `UPDATE_REFERENCES=1 cargo test --package game-render-skia --test screenshots`.
- **Coverage:** see [Code coverage](#code-coverage) below; it must never drop.
- **Gameplay animation:** the deployment records it from the scripted demo in
  `crates/gameplay-recorder/src/demo.rs` and publishes it with the game, as `gameplay.webp`. The recorder's tests
  check that the demo still plays to its end; if a change breaks it, update the demo. `make gameplay` records it
  into `dist/` (in about 2 s), and `--frames DIR` also saves every frame as a PNG to look at:
  `cargo run --release --package gameplay-recorder -- dist/gameplay.webp --frames dist/frames`.
- **Assets:** new recordings or melodies must be public domain or CC0 (or clearly licensed without NC/ND terms),
  and get an entry in [CREDITS.md](CREDITS.md) with source, author, licence and changes; `make test` checks that
  every file in `assets/` has one. Add them to the service worker's list, too.
- **Changelog:** add a line to [CHANGELOG.md](CHANGELOG.md) under *Unreleased*.

## Pull requests

1. Fork the repository and create a branch for your change.
2. Keep pull requests focused: one fix or feature per pull request.
3. Write commit messages in the imperative mood ("Add …", "Fix …"), with a short summary line.
4. Run `make ci` before asking for a merge.
5. Fill in the pull request template.

`make ci` runs every check locally, in the same pinned Nix environment as GitHub: the tests, the hooks, the Rust
build with clippy and the size budget, the licences, the coverage, the gameplay demo and the playtest. GitHub runs the same
checks for every release, not for every pull request. For quick feedback, `make check` runs only the JavaScript
tests.

## Code coverage

`make coverage` runs the Rust tests natively with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)
(in the dev shell) and counts which lines they run. It prints the line coverage per crate and writes:

- `target/coverage/html/index.html`: the report, with every line marked as covered or not;
- `target/coverage/lcov.info`: the same in LCOV format, for editors that show coverage next to the code;
- `target/coverage/summary.json`, `summary.md` and `badge.json`: the totals, the table and the README's badge.

The deployment publishes the report of `main` at <https://sivizius.github.io/anubis-must-paint-the-wall/coverage/>,
and the badge reads `coverage/badge.json` from there.

**The threshold.** 100 % is not the goal, but the coverage must never drop: `make coverage` (and so `make ci`, the
deployment and the release CI) fails if the line coverage is below `COVERAGE_MIN` in the `Makefile`, the coverage
measured when it was last raised, rounded down to a whole per cent. When your change raises the coverage, raise
`COVERAGE_MIN` to the new total, rounded down, in the same pull request. Never lower it: test the new code instead.

**What isn't measured.** The browser glue in `game-web` calls `web-sys` and `js-sys` at run time, which only works
in a browser (natively, those calls panic), so it can't be tested natively, and coverage tools can't measure code
that runs as WebAssembly. These files are left out of the report (`COVERAGE_GLUE` in the `Makefile`):

| Files in `crates/game-web/src/`                                                              | What they do in the browser                                   |
| -------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `lib.rs`, `app.rs`                                                                           | Start the game and connect it to the page                     |
| `events.rs`, `force_touch.rs`, `full_screen.rs`                                              | Listen to browser events, deep presses and the Fullscreen API |
| `js.rs`, `storage.rs`, `share.rs`                                                            | Optional browser APIs, `localStorage` and the Web Share API   |
| every file in `audio/`                                                                       | Web Audio: nodes, decoding, scheduling, media controls        |
| `device/mod.rs`, `vibration.rs`, `wake_lock.rs`                                              | Vibration, gamepad rumble and the Screen Wake Lock API        |

Nor is `crates/game-render-gpu/src/renderer.rs` (`COVERAGE_GPU`), which opens the GPU and draws on it: CI has no
GPU, nor a software renderer. The canvas it draws, with the paths, paints and text, is measured; the screenshot
tests that run it on a GPU are ignored by default (see [GPU rendering](docs/gpu-rendering.md) for running them).

Likewise in `game-desktop`, whose glue needs a display and gamepads (`COVERAGE_DESKTOP_GLUE`): `main.rs` (the
command line), `window.rs` (the window, its events and the frames, with winit and softbuffer) and `devices.rs` (the
gamepads and their motors, with gilrs). Its logic is in `app.rs`, `input/`, `haptics.rs`, `settings.rs` and
`pixels.rs`, which are measured.

Their logic, as far as it can be, lives in files that are measured: the input (`input/`), everything that decides
what sounds when (`crates/game-audio`), rumble patterns (`device/rumble.rs`). Files that mix glue with tested logic
(`canvas.rs`, `page.rs`, `debug.rs`, `main_loop.rs`, …) are measured as they are, glue
included; moving logic out of the glue is a good way to raise the coverage. Leave out a new file only if it is
glue in the same sense, add it to `COVERAGE_GLUE` and to this table.

## Licence

The project is licensed under the [EUPL-1.2](LICENSE). By contributing, you agree that your contributions
are licensed under the same licence.
