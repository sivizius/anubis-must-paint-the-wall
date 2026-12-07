# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Each version is also published as a
[GitHub release](https://github.com/sivizius/anubis-must-paint-the-wall/releases).

## [Unreleased]

## [2.0.0] - 2026-12-07

Anubis leaves the browser: the game is now also a native desktop app for Linux, Windows and macOS, a window of its
own without a browser or web view, with native music and sound effects, gamepads and their rumble. Every release
has it ready to download. The browser version plays as before. Under the bonnet: a GPU drawing backend to try,
code coverage measured and published, and the README's animation recorded in Rust as an animated WebP.

### Added

- **The desktop app** (#54): `anubis-must-paint-the-wall` plays the game in a window of its own, on Linux (X11 and
  Wayland), Windows and macOS. It plays like the browser version: the same keyboard, mouse and touch controls,
  gamepads in the same mapping, scaled and letterboxed, sharp on high-DPI screens, resizable, and in full screen
  with `F` or `F11` (or `--full-screen`). The gamepad rumbles like in the browser: pulses when Anubis picks up the
  cat and puts it down, and a purr while he carries or pets it (`V` switches it off). The game pauses when the
  window loses the focus. The paint and the switches are kept in your configuration directory, and **Share**
  copies the result to the clipboard. `--help` lists the controls.
- **Music and sound effects in the desktop app**, played natively (ALSA on Linux, WASAPI on Windows, Core Audio on
  macOS): the same melodies on the same synthesised instruments (the plucked oud, the ney with vibrato and breath,
  the horn, the frame drum, the drone), with the same reverb, and the same recordings. Without a sound output,
  the game stays silent.
- **Downloads for every release** (#55): the desktop app for Linux (x86_64 and aarch64, `.tar.gz`, glibc 2.35 or
  newer, with a `.desktop` file and icons), Windows 10 or later (x86_64, `.zip`, with the game's icon, no console
  window and no need for the Visual C++ Redistributable) and macOS 11 or later (an app bundle for Apple silicon and
  Intel, ad-hoc signed, `.zip`). Each holds a `README.txt`, `LICENSE`, `CREDITS.md`, the font's `OFL.txt` and
  `THIRD-PARTY-LICENCES.txt`, the licences of every Rust crate in the program. `SHA256SUMS` has the checksums of all
  downloads. The programs are not signed by Microsoft or notarised by Apple:
  [INSTALL.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/v2.0.0/INSTALL.md#desktop-app) explains
  how to start them on each system.
- With Nix, `nix run github:sivizius/anubis-must-paint-the-wall#desktop` plays the desktop app, and
  `nix build .#desktop` builds it, with a `.desktop` file and icons.
- A native drawing backend (#53): `crates/game-render-skia` draws the game with
  [tiny-skia](https://github.com/linebender/tiny-skia) on the CPU, with its text in the embedded Noto Sans (SIL
  Open Font License 1.1). The desktop app uses it: no GPU or OpenGL needed. It looks like the browser version,
  apart from the font.
- Drawing on the GPU, to try (#65): `crates/game-render-gpu` draws the game with
  [vello](https://github.com/linebender/vello) on [wgpu](https://wgpu.rs) (Vulkan, Metal, Direct3D 12, OpenGL
  4.3+), off-screen or into a window. The desktop app does not use it yet;
  `cargo run --profile fast --package game-render-gpu --example gpu_frame_time` compares both backends from
  800 × 450 to 3840 × 2160, and
  [docs/gpu-rendering.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/v2.0.0/docs/gpu-rendering.md)
  compares vello, femtovg, Skia and lyon, with measurements and a recommendation.
- Code coverage (#59, #60, #61): `make coverage` measures which lines the Rust tests run, with `cargo llvm-cov`,
  and writes a report that marks each line. The deployment publishes it at
  [/coverage/](https://sivizius.github.io/anubis-must-paint-the-wall/coverage/), with a badge in the README.
  `make ci` and the release CI fail if the line coverage drops below 91 %; the release CI shows the coverage per
  crate in its job summary.
- Screenshot tests in `cargo test`: the start of the day, painting from the ladder, carrying and petting the cat,
  the night, the three end screens and the pause screen, compared with reference images (`UPDATE_REFERENCES=1`
  regenerates them); the GPU backend's tests compare with the same references (ignored by default, as they need a
  GPU or a software renderer). `cargo run --profile fast --package game-render-skia --example frame_time`
  measures how long a frame takes.
- `cargo run --release --package game-audio-native --example render -- excerpt.wav` renders an excerpt of the
  native sound without a sound card; the tests check such renders by their levels.
- `.github/workflows/desktop.yml` builds and packs the desktop app on each platform (`tools/package-desktop.sh`);
  the release workflow calls it, and it can be started by hand to try the builds before a release.
  `make third-party-licences` writes `THIRD-PARTY-LICENCES.txt` with
  [cargo-about](https://github.com/EmbarkStudios/cargo-about); `make ci` checks it offline.
- A `desktop` build profile, optimised for speed: a frame at 1280 × 720 takes about 7 ms on the CPU, less than half
  as long as with the size-optimised `release` profile.

### Changed

- The gameplay animation in the README is now an animated, lossless WebP recorded in Rust, without a browser or
  ImageMagick (#69): `crates/gameplay-recorder` plays the scripted demo on `game-core` and draws each frame with
  tiny-skia. At twice the frame rate (30 fps instead of 15) and in full colour (instead of 160 colours), it is
  smaller than the GIF was: 3.3 MB instead of 4.0 MB, recorded in about 2 s. `make gameplay` (or `make gif`)
  writes `dist/gameplay.webp`; the deployment publishes it and the releases attach it. ImageMagick and
  `tools/record-gameplay.mjs` are gone.
- Everything that decides what sounds when (the melodies and their arrangement, the cues of events and steps, the
  purr, the tunes at the end of the day, the switches) moved from `game-web` into the new crate
  `crates/game-audio`, without any platform, shared by the browser and the desktop app. The browser sounds as
  before.
- `cargo deny` also checks the dependencies on Windows and macOS, and allows the Mozilla Public License 2.0 (the
  MP3 decoder [Symphonia](https://github.com/pdeljanov/Symphonia); the EUPL-1.2 lists it as compatible) and the
  Boost Software License 1.0 (permissive, like MIT; the clipboard on Windows).
- Faster checks: the playtest advances the game without drawing it (`make playtest` takes 2 s instead of 25 s),
  and `make ci` only checks that the animation's demo still plays (`make demo-check`); a warm `make ci` takes a few
  seconds instead of about 150 s.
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

[Unreleased]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v2.0.0...HEAD
[2.0.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.3.0...v2.0.0
[1.3.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/sivizius/anubis-must-paint-the-wall/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/sivizius/anubis-must-paint-the-wall/releases/tag/v1.0.0
