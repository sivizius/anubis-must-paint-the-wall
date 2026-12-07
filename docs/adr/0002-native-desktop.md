# ADR 0002: A native desktop app, without a browser

- **Status:** accepted; implemented in v2.0.0.
- **Date:** 2026-12-07
- **Issues:** #53 (drawing), #65 (drawing on the GPU), #54 (the app), #55 (release builds), #56 (documentation and
  release)

## Context

Up to v1.3.0, the game only ran in the browser. [ADR 0001](0001-rust-wasm.md) kept a desktop version in view: the
game logic (`game-core`) and the drawing (`game-render`, against a small `Canvas` trait) have no browser dependency.
v2.0.0 makes the game a native program for Linux, Windows and macOS: a window of its own, **no browser and no web
view** (so no Electron, Tauri or WebView2), playing like the browser version, with sound, gamepads and rumble.

The project's rules stay: dependencies under licences compatible with the EUPL-1.2, reproducible builds through Nix,
everything tested, and nothing for players to install besides the program.

## Decisions

### 1. Drawing on the CPU with tiny-skia, shown with softbuffer, in a winit window

```text
crates/game-render-skia/   the Canvas trait on tiny-skia, with the embedded Noto Sans (skrifa)
crates/game-desktop/       the program: winit, softbuffer, gilrs, settings, clipboard
```

- [tiny-skia](https://github.com/linebender/tiny-skia) implements every operation of the `Canvas` trait (paths,
  gradients, clipping, transforms, the "lighter" composite mode, images), with anti-aliasing close to the browser's.
  Text is drawn from the glyph outlines of Noto Sans (SIL Open Font License 1.1), read with skrifa and built into
  the program.
- [winit](https://github.com/rust-windowing/winit) opens the window and delivers the keyboard, mouse and touch
  events on X11, Wayland, Windows and macOS; [softbuffer](https://github.com/rust-windowing/softbuffer) shows the
  pixels in it. On Linux, the X11 and Wayland libraries are loaded at run time, so one build runs on both.

Why the CPU by default:

- **Pure Rust**, no C or C++ to build, so it builds in Nix like the rest and the Windows and macOS code can be
  checked from Linux.
- **No GPU requirement:** it runs on any computer, in a virtual machine, over remote desktop and under `xvfb-run` in
  CI, with no driver problems to support.
- **Fast enough, measured:** in the `desktop` profile (opt-level 3), a frame takes about 4 ms at 800 × 450, 7 ms at
  1280 × 720 and 15 ms at 1920 × 1080, on one thread. Windows larger than full HD are drawn at a whole fraction of
  their size and shown enlarged, so a frame never exceeds full HD's cost.
- **Testable:** the same backend renders screenshots in `cargo test`, compared with reference images, and records
  the README's gameplay animation (`gameplay-recorder`).

The main loop, the fixed steps of 1/60 s and the input mapping follow `game-web`, so both versions play alike. The
window pauses the game when it loses the focus or is minimised, as a hidden page does in the browser.

### 2. vello on the GPU, optional

`crates/game-render-gpu` implements the same trait on [vello](https://github.com/linebender/vello) and
[wgpu](https://wgpu.rs). Its CPU cost per frame is well under a millisecond at any size, but it needs compute shaders
(Vulkan, Metal, Direct3D 12 or OpenGL 4.3+), adds about 3.7 MB to the program, and has not yet been measured on real
GPUs. The app therefore ships with tiny-skia only; vello stays a backend to try, with its screenshot tests and a
benchmark. [GPU rendering](../gpu-rendering.md) compares the candidates (vello, femtovg, Skia, lyon), with the
measurements and the conditions for making vello the default where a real GPU is found.

### 3. Native sound, with the decisions shared with the browser

```text
crates/game-audio/          what sounds when: melodies, arrangement, cues, purr, jingles, switches; no platform
crates/game-audio-native/   plays it: a software synthesiser and the recordings, through cpal
crates/game-web/src/audio/  plays it in the browser, with Web Audio
```

- Everything that decides what plays and when moved from `game-web` into `game-audio`, tested without a sound
  card, so both versions sound alike and cannot drift apart.
- `game-audio-native` rebuilds the Web Audio instruments (oscillators, envelopes, filters, reverb, compressor) as a
  small software synthesiser, rather than reimplementing the Web Audio API. The game's thread sends it commands
  through a lock-free queue ([rtrb](https://github.com/mgeier/rtrb)), so the audio callback never allocates, locks
  or waits.
- [cpal](https://github.com/RustAudio/cpal) is the sound output (ALSA on Linux, WASAPI on Windows, Core Audio on
  macOS); [Symphonia](https://github.com/pdeljanov/Symphonia) decodes the MP3 recordings, in pure Rust, with only its
  MP3 decoder. Melodies and recordings are built into the program. Without a sound output the game stays silent.

### 4. Gamepads with gilrs, the clipboard with arboard

[gilrs](https://gitlab.com/gilrs-project/gilrs) reads gamepads (evdev on Linux, XInput on Windows, IOKit on
macOS) and drives their rumble, in the browser's mapping. [arboard](https://github.com/1Password/arboard) copies the
shared result, as text, to the clipboard. The settings (paint, music, effects, rumble) are small files in the
platform's configuration directory.

### 5. Distribution: archives per platform, and Nix

- `.github/workflows/desktop.yml` builds on each platform's own runner, with the Rust version of the Nix development
  shell installed by rustup (Nix-built binaries would not run outside Nix), and `tools/package-desktop.sh` packs
  each build: Linux x86_64 and aarch64 as `.tar.gz` (built on Ubuntu 22.04, so glibc 2.35 or newer, with a
  `.desktop` file and icons), Windows x86_64 as `.zip` (a GUI program with its icon), macOS as a universal app
  bundle in a `.zip`. The release workflow attaches them with `SHA256SUMS`. It can be started by hand to test the
  builds before a release.
- **Not signed or notarised:** signing for Windows and notarisation for macOS need a paid certificate or developer
  account in someone's name. The macOS bundle is signed ad hoc (Apple silicon runs nothing unsigned); INSTALL.md
  explains how to start the programs past SmartScreen and Gatekeeper.
- `nix run .#desktop` and `nix build .#desktop` build the app with Nix, with a run path to the X11 and Wayland
  libraries it loads, a `.desktop` file and icons; `nix flake check` builds it too.
- No installers, app stores or Flatpak for now: an archive with one program needs no installation.

### 6. Licences

- `cargo deny` checks the dependencies for Linux, Windows, macOS and WebAssembly. Besides the permissive licences
  allowed before, it now allows the **MPL-2.0** (Symphonia), which the EUPL-1.2's appendix lists as compatible, and
  the **BSL-1.0** (the clipboard on Windows), which is permissive like MIT.
- MIT, BSD and Apache-2.0 ask for their texts to come with the program: each archive has
  `THIRD-PARTY-LICENCES.txt`, every Rust crate built into the app with its licence, generated by
  [cargo-about](https://github.com/EmbarkStudios/cargo-about) (`make third-party-licences`, checked in `make ci`),
  besides `LICENSE`, `CREDITS.md` and the font's `OFL.txt`.

## Consequences

- The game has two front ends to keep alike: `game-web` and `game-desktop` share the core, the drawing and the
  sound decisions, but each has its own main loop and input glue. Changes to controls are made in both.
- Some browser features are not in the app: deep presses (the two secrets), the media controls and the share
  sheet; **Share** copies text only.
- The text looks slightly different from the browser's, which uses the system's font.
- Frame times grow with the window's pixels; large windows are drawn smaller. If that is not enough, vello is ready
  behind the same trait.
- Releases take longer (four builds on three operating systems) and need a manual test on each system first (see
  the maintainer handbook).
- The window and gamepad glue needs a display and devices, so it is left out of the coverage, like the browser glue.
