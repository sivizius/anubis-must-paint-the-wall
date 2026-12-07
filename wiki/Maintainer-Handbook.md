# Maintainer handbook

How the project fits together. For setting up and the coding guidelines, see
[CONTRIBUTING.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/CONTRIBUTING.md).

## The game

The game is written in Rust. It runs in the browser, compiled to WebAssembly (see
[ADR 0001](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/docs/adr/0001-rust-wasm.md)), and as a
native desktop app (see
[ADR 0002](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/docs/adr/0002-native-desktop.md)). The
crates:

- **`game-core`:** all game logic, without any browser dependency: configuration, layout, paints, the paint on
  the wall and its coverage, player, ladder, cat, the day cycle, outcomes, input mapping and events.
- **`game-render`:** all drawing, written once against a small `Canvas` trait: the room, the view through the
  windows, Anubis, the cats, the HUD, the buttons in the left margin, the end screens and the credits.
- **`game-web`:** the browser layer: the main loop (fixed 1/60 s steps), keyboard, pointer, touch and gamepad
  input, storage, the `Canvas` trait on the 2D canvas, sound (`audio/`, on the Web Audio API) and the debug API
  `window.anubis` (`anubis.audio()` tells which sounds started).
- **`game-audio`:** what sounds when, without any platform: the melodies and their arrangement, the cues of events
  and steps, the purr, the tunes at the end of the day, the switches. Both players only carry it out.
- **`game-render-skia`:** the `Canvas` trait on tiny-skia, on the CPU, with the embedded Noto Sans; screenshot tests
  against reference images.
- **`game-audio-native`:** the native sound: a software synthesiser of the Web Audio instruments and the recordings
  (decoded with Symphonia), played through cpal; the audio callback neither allocates nor locks.
- **`game-desktop`:** the desktop app (`anubis-must-paint-the-wall`): winit, softbuffer, gilrs, the settings, the
  clipboard; the main loop and the input mapping as in `game-web`.
- **`game-render-gpu`:** the `Canvas` trait on vello and wgpu, to try; not used by the app yet (see
  [GPU rendering](https://github.com/sivizius/anubis-must-paint-the-wall/blob/main/docs/gpu-rendering.md)).
- **`gameplay-recorder`:** records the README's gameplay animation (below).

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

Every release from v2.0.0 on has the desktop app, so try its builds before tagging:

1. **Prepare the release** in a pull request: in `CHANGELOG.md`, turn *Unreleased* into a section for the new version
    with the date, a short summary for players and the entries grouped (*Added*, *Changed*, *Fixed*, *Removed*), keep an
    empty *Unreleased* section above it, and add the comparison links at the bottom. Set the version in `package.json`
    and `Cargo.toml`, then `cargo update --workspace` (for `Cargo.lock`). `tools/release-notes.sh X.Y.Z` shows the
    release notes as GitHub will (`make ci` checks that they exist and that the versions agree).
2. **Run the Desktop workflow by hand** on that branch: *Actions → Desktop → Run workflow* (see below). All four builds
    must pass.
3. **Test the artefacts** of that run on each system: download `desktop-<target>`, unpack it, and check that the archive
    is named for the new version, that the game starts (on Windows past SmartScreen, on macOS with right-click →
    *Open*), that it shows the right version (`--version`), plays sound, takes a gamepad and goes to full screen, and
    that the archive holds `README.txt`, `LICENSE`, `CREDITS.md`, `OFL.txt` and `THIRD-PARTY-LICENCES.txt`.
4. **Merge** the pull request once `make ci` passes.
5. **Tag** the merge on `main` and push the tag: `git tag -a vX.Y.Z -m "vX.Y.Z" && git push origin vX.Y.Z`.
6. The release workflow runs CI and the Desktop workflow again, builds the site archive and the gameplay animation,
    checks that the tag matches the versions in `package.json` and `Cargo.toml` and that all four desktop archives are
    there, and creates the GitHub release with notes from `CHANGELOG.md` (with a list of the downloads), every archive,
    the animation and their checksums (`SHA256SUMS`). If a step fails, nothing is published: fix it on `main`, delete
    the tag and tag again.
7. **Afterwards:** download an archive from the release, check it against `SHA256SUMS`, and read the release notes on
    GitHub.

## Desktop builds

`.github/workflows/desktop.yml` builds the desktop app (`crates/game-desktop`) in the `desktop` profile on each
platform's own runner, with Rust from `rustup` (not Nix: the binaries must run outside of it), and packs each build
with `tools/package-desktop.sh` into
`anubis-must-paint-the-wall-vX.Y.Z-<target>.tar.gz` or `.zip`, `X.Y.Z` being the version in `Cargo.toml`:

| Target                      | Runner             | Archive                                                                            |
| --------------------------- | ------------------ | ---------------------------------------------------------------------------------- |
| `x86_64-unknown-linux-gnu`  | `ubuntu-22.04`     | `.tar.gz`: the program, its `.desktop` file, the icon (PNG and SVG)                |
| `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | the same                                                                           |
| `x86_64-pc-windows-msvc`    | `windows-latest`   | `.zip`: `anubis-must-paint-the-wall.exe`, with its icon built in                   |
| `universal-apple-darwin`    | `macos-latest`     | `.zip`: `Anubis MUST Paint the Wall.app`, Apple silicon and Intel joined by `lipo` |

Every archive holds a single folder with the program, `README.txt` (how to run it, what it needs), `LICENSE`,
`CREDITS.md`, `OFL.txt` (the licence of the built-in font, which must come with it) and `THIRD-PARTY-LICENCES.txt`.

A first job prepares what all builds share:

- **The Rust version:** the `rustc` of the flake's nixpkgs, the one `nix develop` and `make ci` use; the builds
  install exactly that version with `rustup`. Updating `flake.lock` updates it, so there is nothing else to bump.
- **`THIRD-PARTY-LICENCES.txt`:** `make third-party-licences` (cargo-about, configured in `about.toml`, with the
  template `tools/third-party-licences.hbs`) lists every Rust crate built into the desktop app on any of its
  platforms, with its licence, and the texts of those licences, which MIT, BSD and Apache-2.0 ask to come with the
  program. `make ci` generates it too, so a crate whose licence cargo-about cannot find fails before a release.

- **Linux:** built on Ubuntu 22.04, so it needs glibc 2.35 or newer (Debian 12, Raspberry Pi OS bookworm). Don't
  move to a newer runner without need: it would raise that minimum. It links ALSA and libudev, and loads X11 or
  Wayland at run time (`dlopen`), like the Nix package. The job prints its libraries and newest glibc symbol, and
  plays it for five seconds under `xvfb-run`.
- **Windows:** the release build is a GUI program (`windows_subsystem = "windows"`): no console window. `--help` and
  errors go to a message box unless the output is redirected. `crates/game-desktop/build.rs` builds `icon.ico` and the
  version information into the `.exe` with `winresource` and the SDK's `rc.exe`; the window shows the same icon.
  `icon.ico` stores its six sizes as PNG; `tools/windows-icon.py` shows how to make it again.
  Not signed: SmartScreen warns on first start.
- **macOS:** both architectures are built and joined with `lipo`; the packing makes the `.icns` from
  `icon-512.png` with `sips` and `iconutil`, writes `Info.plist` (minimum macOS 11) and signs the bundle ad hoc
  (`codesign -s -`). Not notarised: Gatekeeper asks once (see INSTALL.md).

**Test the builds before a release:** on GitHub, *Actions → Desktop → Run workflow*, choose the branch (`main`, or
the release's pull request) and run it. Each target's archive is an artefact of the run (`desktop-<target>`, kept
14 days); download, unpack and play them on each system. The release workflow calls the same workflow after CI,
waits for all four, writes `SHA256SUMS` and attaches everything to the release.

Locally, the Linux archive is made the same way (in `nix develop`; the result needs the X11/Wayland libraries on
the library path on NixOS, where `nix run .#desktop` is the better choice):

```sh
cargo build --profile desktop --package game-desktop
make third-party-licences
tools/package-desktop.sh 2.0.0 x86_64-unknown-linux-gnu target/desktop/anubis-must-paint-the-wall
```

The Windows and macOS code can be checked from Linux with rustup's standard libraries for those targets, e.g.
`cargo clippy --target x86_64-pc-windows-msvc --workspace --all-targets` (likewise `aarch64-apple-darwin`): the
dependencies are pure Rust apart from the system libraries they link at the end.

## This wiki

The pages live in `wiki/` in the repository. `.github/workflows/wiki.yml` copies them to the GitHub wiki whenever
they change on `main`, so edit them through pull requests.
