# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Each version is also published as a
[GitHub release](https://github.com/sivizius/anubis-must-paint-the-wall/releases).

## [Unreleased]

### Added

- The native desktop app (#54): `crates/game-desktop`, the program `anubis-must-paint-the-wall`, plays the game in
  a window of its own, without a browser or web view: [winit](https://github.com/rust-windowing/winit) for the
  window (X11 and Wayland on Linux, Windows, macOS), tiny-skia for the drawing and
  [softbuffer](https://github.com/rust-windowing/softbuffer) to show it, scaled and letterboxed like the browser
  version, sharp on high-DPI screens, resizable, and in full screen with `F` or `F11`. The same main loop with fixed
  steps of 1/60 s, the same keyboard and mouse (and touch) controls, gamepads with
  [gilrs](https://gitlab.com/gilrs-project/gilrs) in the same mapping, and the same rumble: pulses when Anubis picks
  up the cat and puts it down, and a purr while he carries or pets it (`V` switches it off). The paint and the
  switches are kept in the platform's configuration directory; **Share** copies the result to the clipboard
  ([arboard](https://github.com/1Password/arboard)). It pauses when the window loses the focus. The sound attaches
  through a small trait, `GameAudio`; until then the app is silent. `nix run .#desktop` plays it, `nix build
  .#desktop` builds it (with a `.desktop` file and icons), and `nix flake check` builds it too.
- The desktop app plays the music and sound effects through the native sound engine (`game-audio-native`);
  without a sound output it stays silent.
- The coverage threshold is raised to 86 %, as the desktop app's logic is tested (its window and gamepad glue is
  left out of the report, like the browser glue).
- A `desktop` profile in `Cargo.toml` (optimised for speed): drawing on the CPU takes about 7 ms per frame at
  1280 × 720, less than half as long as with the size-optimised `release` profile.
- `cargo deny` also checks the dependencies on Windows and macOS, and allows the Boost Software License 1.0
  (permissive, like MIT; the clipboard on Windows).
- Desktop releases (#55): every release has the desktop app for Linux (x86_64 and aarch64, `.tar.gz`), Windows
  (x86_64, `.zip`) and macOS (an app bundle for Apple silicon and Intel, ad-hoc signed, `.zip`), each with
  `LICENSE`, `CREDITS.md`, the font's `OFL.txt`, a `README.txt` and `THIRD-PARTY-LICENCES.txt` (every Rust crate in
  the program with its licence text, made by [cargo-about](https://github.com/EmbarkStudios/cargo-about) with
  `make third-party-licences`), and a `SHA256SUMS` file. The Linux builds need glibc 2.35 or newer (Debian 12,
  Ubuntu 22.04), and all builds use the Rust version of the Nix development shell. They are built by
  `.github/workflows/desktop.yml`, which can also be started by hand to try the builds before a release, and packed
  by `tools/package-desktop.sh`. INSTALL.md explains how to run them on each system, and the release notes list the
  downloads.
- The Windows build links the C runtime statically: it needs no Visual C++ Redistributable.
- On Windows, the release build of the desktop app opens no console window (its help and errors appear in a message
  box unless redirected, with [win-msgbox](https://github.com/Nerixyz/win-msgbox)), and has the game's icon, built
  in with [winresource](https://github.com/BenjaminRi/winresource).

- Code coverage (#59, #60, #61): `make coverage` measures which lines the Rust tests run, with `cargo llvm-cov`,
  and writes a report that marks each line, in `target/coverage/html`. The deployment publishes it at
  [/coverage/](https://sivizius.github.io/anubis-must-paint-the-wall/coverage/), with a badge in the README.
  `make ci` and the release CI fail if the line coverage drops below its threshold (84 %); the release CI also
  shows the coverage per crate in its job summary.
- A native drawing backend, the first step towards a desktop version (#53): `crates/game-render-skia` draws the
  game with [tiny-skia](https://github.com/linebender/tiny-skia) on the CPU, without a browser, and its text with
  the embedded Noto Sans (SIL Open Font License 1.1). It looks like the browser version, apart from the font.
- Screenshot tests in `cargo test`: the start of the day, painting from the ladder, carrying and petting the cat,
  the night, the three end screens and the pause screen, compared with reference images
  (`UPDATE_REFERENCES=1` regenerates them). `cargo run --profile fast --package game-render-skia --example
  frame_time` measures how long a frame takes: about 4 ms at 800 × 450 and 15 ms at 1920 × 1080 here.
- Native sound for the desktop version: `crates/game-audio-native` plays the same music and effects without a
  browser, through [cpal](https://github.com/RustAudio/cpal) (on Linux, ALSA). A small software synthesiser rebuilds
  the Web Audio instruments (the plucked oud with its two strings and filter sweep, the ney with vibrato and breath,
  the horn, the frame drum, the drone), with the same reverb and compressor; the recordings are decoded with
  [Symphonia](https://github.com/pdeljanov/Symphonia)'s MP3 decoder (MPL-2.0, which the EUPL-1.2 lists as
  compatible). Melodies and recordings are built into the program. The audio callback never allocates or locks: the
  game sends it commands through a lock-free queue. `cargo run --release --package game-audio-native --example
  render -- excerpt.wav` renders an excerpt without a sound card, and the tests check such renders by their levels.

- Drawing on the GPU, explored (#65): `crates/game-render-gpu` draws the game with
  [vello](https://github.com/linebender/vello) on [wgpu](https://wgpu.rs) (Vulkan, Metal, Direct3D 12, OpenGL 4.3+),
  off-screen or into a window, with the same Noto Sans; tiny-skia stays the fallback. Its screenshot tests compare
  it with tiny-skia's references (ignored by default, as they need a GPU or a software renderer), and
  `cargo run --profile fast --package game-render-gpu --example gpu_frame_time` compares both backends from
  800 × 450 to 3840 × 2160. [docs/gpu-rendering.md](docs/gpu-rendering.md) compares vello, femtovg, Skia and lyon,
  with the measurements and a recommendation. The coverage threshold rises to 85 %.

### Changed

- The gameplay animation in the README is recorded in Rust, without a browser or ImageMagick (#69):
  `crates/gameplay-recorder` plays the scripted demo on `game-core`, draws each frame with tiny-skia and encodes
  an animated, lossless WebP with the pure-Rust `image-webp`, storing only what changed between frames. At twice the
  frame rate (30 fps instead of 15) and in full colour (instead of 160 colours), it is smaller than the GIF was:
  3.3 MB instead of 4.0 MB, recorded in about 2 s. `make gameplay` (or `make gif`) writes `dist/gameplay.webp`;
  the deployment publishes it and the releases attach it. ImageMagick and `tools/record-gameplay.mjs` are gone,
  and `make ci` checks the demo with the Rust tests.
- Everything that decides what sounds when (the melodies and their arrangement, the cues of events and steps, the
  purr, the tunes at the end of the day, the switches) moved from `game-web` into the new crate
  `crates/game-audio`, without any platform; `game-web` only plays it with Web Audio, and sounds as before.
- The playtest advances the game without drawing it: `make playtest` takes 2 s instead of 25 s.
- `make ci` only checks that the gameplay animation's demo still plays (`make demo-check`); the deployment and
  the releases still record the animation. A warm `make ci` now takes a few seconds (4 s here, from about 150 s
  before this work).
- `make seed-target` starts a new worktree's `target/` from another checkout's, so its first build only compiles
  our own crates (4 s instead of about 40 s); `make warm-target` prepares it for all build profiles.

## [1.3.0] - 2026-12-06

The browser joins in: pause, full screen, sharing your result, media controls, and two secrets for a deep press.
Building and checking the game got much faster.

### Added

- Pause the game with `P` or `Esc`, or Start on a gamepad; the same keys, or a click or tap anywhere, continue
  (#36). The game also pauses when the page is hidden, and stays paused until you come back to it. Nothing moves
  while paused, and haptics stop.
- Two secrets for a deep press (Force Touch, a pen pressed hard, or a pressure-sensitive screen); see the player
  guide in the wiki, if you don't mind spoilers (#74).
- A **Pause** button in the touch controls, next to **Paint**; it reads **Continue** while paused (#36).
- Full screen with `F` or the **Full screen** button in the touch controls, where the browser supports it (#35). On
  phones the game then turns to landscape, where the browser allows it. It is not offered when the game is installed
  and already runs in full screen, nor on iPhones, which only allow full screen for videos.
- Share the result from the end screen with **Share** or `S` (#37): a good-humoured line about your day, with the
  paint, the time and the link, and a picture of the wall where the share sheet takes files. Without a share sheet,
  the line and the link are copied to the clipboard, and the button says "Copied!".
- Media controls for the music (#38): the system shows the melody playing with the game's icon, and media keys and
  lock screens switch the music on (play) and off (pause), while the game goes on.
- The debug API can pause and resume the game and make deep presses (`anubis.pause()`, `anubis.resume()`,
  `anubis.deepPress(x, y)`).

### Changed

- Faster builds: the Nix build caches the Rust dependencies as their own derivations (with crane), and formatting,
  clippy and the tests are separate checks that run in parallel. After a change to the code, `nix flake check`
  takes about 10 s instead of about 90 s.
- `make dev`: a fast local loop. It rebuilds the game on every change in about half a second (a new `fast` build
  profile: optimised, but incremental and without link-time optimisation) and serves it on port 8001.

## [1.2.0] - 2026-12-06

Ancient Egypt can now be heard: music synthesised from public-domain melodies, a cat that meows and purrs, and
sound effects. Phones and gamepads join in when Anubis carries the cat.

### Added

- Music, synthesised with Web Audio from transcribed melodies on an oud, a ney, a horn, a frame drum and a drone:
  E. W. Lane's Egyptian songs during the day and, from sunset, the trumpet theme of Verdi's *Aida*, faster and
  with more drums. It starts with the first key press, click or tap, as browsers require.
- Cat sounds: a meow when the cat wakes up, and purring while Anubis carries or pets it.
- Sound effects: footsteps, the ladder being grabbed, carried and set down, creaking rungs while climbing, a fanfare
  from *Aida* for a finished wall, and the end of a Lane song, slow and low, for the other endings. Painting stays
  silent.
- Music and sound effects can be switched off separately with `M` and `N`, the buttons in the left margin, or the
  gamepad's Back and Y buttons; the game remembers the choice.
- Credits for the music and sounds: in the README, in the game (`I` or the **i** button) and in the release
  archive (`CREDITS.md`), with a test that every audio file is credited.
- Phones vibrate gently when Anubis picks up the cat and when it is back in its bed, and nowhere else (#31).
- Gamepads rumble along, and purr softly at the rhythm of a cat's breathing while Anubis carries or pets the cat
  (#32).
- The screen stays awake during a game, so it doesn't dim while you play with a gamepad (#34).
- Vibration and rumble can be switched off with `V` or the phone button in the left margin (#33); the choice is
  remembered in the browser.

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

[Unreleased]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.3.0...HEAD
[1.3.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/sivizius/anubis-must-paint-the-wall/releases/tag/v1.0.0
