# Installing and running

Anubis MUST Paint the Wall is written in Rust and plays in two ways: in the browser, as WebAssembly, and as a native
[desktop app](#desktop-app) for Linux, Windows and macOS. Both play the same game.

The browser version is a static site: a page, the compiled game (`game_web_bg.wasm` with its JavaScript glue),
styles, a web app manifest, a service worker for offline play, and icons. Players need nothing installed. It must
be served over HTTP: browsers don't load WebAssembly from files opened directly (`file://`).

## Play online

The latest version from `main` is deployed to GitHub Pages:
<https://sivizius.github.io/anubis-must-paint-the-wall/>

## Install it as a web app

The game can be installed like an app, with its own icon and window, and then works offline:

- **Android (Chrome):** open the game, then *⋮ → Add to home screen* (or *Install app*).
- **iPhone and iPad (Safari):** open the game, then *Share → Add to Home Screen*.
- **Desktop (Chrome, Edge):** open the game and click the install icon in the address bar, or
  *⋮ → Cast, save and share → Install page as app*.

Installed, it starts in full screen and in landscape. Updates arrive by themselves: the game loads straight from
its offline copy and fetches the new version in the background for the next start.

## Desktop app

From version 2.0.0, every [release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest) has
the desktop app for Linux, Windows and macOS, ready to play: download the archive for your system, unpack it and
start the game. Each archive holds one folder with the program, a `README.txt`, the game's licence (`LICENSE`), the
credits of the sounds, melodies and font (`CREDITS.md`), the font's licence (`OFL.txt`) and the Rust crates built
into the program with their licences (`THIRD-PARTY-LICENCES.txt`). `SHA256SUMS` lists the checksums of all
downloads (`sha256sum --check --ignore-missing SHA256SUMS`).

| System                                     | Download                                                             |
| ------------------------------------------ | -------------------------------------------------------------------- |
| Linux, x86_64 (most PCs)                   | `anubis-must-paint-the-wall-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz`  |
| Linux, aarch64 (64-bit ARM)                | `anubis-must-paint-the-wall-vX.Y.Z-aarch64-unknown-linux-gnu.tar.gz` |
| Windows 10 or 11, x86_64                   | `anubis-must-paint-the-wall-vX.Y.Z-x86_64-pc-windows-msvc.zip`       |
| macOS 11 or later, Apple silicon and Intel | `anubis-must-paint-the-wall-vX.Y.Z-universal-apple-darwin.zip`       |

### Linux

```sh
tar xzf anubis-must-paint-the-wall-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz
cd anubis-must-paint-the-wall-vX.Y.Z-x86_64-unknown-linux-gnu
./anubis-must-paint-the-wall
```

It runs on distributions with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Raspberry Pi OS bookworm, Fedora 36
and their successors), with X11 or Wayland. It links against ALSA (`libasound.so.2`) and libudev (`libudev.so.1`),
and loads the libraries of the session when it starts: libX11, libXcursor, libXi, libXrandr and libxkbcommon-x11
on X11, libwayland-client and libxkbcommon on Wayland. Desktop systems have them all; on Debian or Ubuntu, for example:

```sh
sudo apt install libasound2 libudev1 libx11-6 libxcursor1 libxi6 libxrandr2 libxkbcommon-x11-0 libwayland-client0
```

(`libasound2t64` instead of `libasound2` from Debian 13 and Ubuntu 24.04 on.)

Without a sound card, the game stays silent.

To have the game among your applications, install the program, its `.desktop` file and its icon for your user, from
the unpacked folder (`~/.local/bin` must be on your `PATH`):

```sh
install -Dm755 anubis-must-paint-the-wall ~/.local/bin/anubis-must-paint-the-wall
install -Dm644 anubis-must-paint-the-wall.desktop ~/.local/share/applications/anubis-must-paint-the-wall.desktop
install -Dm644 anubis-must-paint-the-wall.png ~/.local/share/icons/hicolor/512x512/apps/anubis-must-paint-the-wall.png
```

With Nix, `nix run github:sivizius/anubis-must-paint-the-wall/vX.Y.Z#desktop` builds and plays the same version,
on any distribution and on NixOS.

### Windows

Unpack the zip archive (right-click → *Extract All…*) and double-click `anubis-must-paint-the-wall.exe`. The program
is not signed, so Microsoft Defender SmartScreen may warn about an unrecognised app from an unknown publisher:
choose *More info*, then *Run anyway*. It opens no console window; started from a terminal, `--help` and errors show
in a message box, or in the terminal when redirected (`anubis-must-paint-the-wall.exe --help | more`).

### macOS

Unpack the zip archive (Safari does that by itself) and move *Anubis MUST Paint the Wall.app* to *Applications*.
The app is ad-hoc signed but not notarised by Apple, so the first time, macOS refuses to open it, as it cannot check
it for malicious software. Either right-click (or Control-click) the app, choose *Open* and confirm with *Open*; on
macOS 15 and later, try to open it once, then choose *Open Anyway* under *System Settings → Privacy & Security*.
Or remove the quarantine flag in the Terminal:

```sh
xattr -d com.apple.quarantine "/Applications/Anubis MUST Paint the Wall.app"
```

### If something doesn't work

- **No sound:** the game picks the system's default sound output when it starts; without one, it stays silent
  (started from a terminal, it says so). Check that the music (`M`) and the sound effects (`N`) are switched on,
  and that the default output is the one you listen to; on Linux, the sound goes through ALSA, which PipeWire and
  PulseAudio take over on most desktops.
- **The gamepad does nothing:** plug it in and press a button; the game finds gamepads while it runs. On Linux, it
  reads them from `/dev/input`, which desktop sessions open to the user at the screen; elsewhere (over SSH, in a
  container), your user needs read and write access to the gamepad's `/dev/input/event*` device. On Windows, the
  game supports XInput gamepads (Xbox and compatible).
- **The game paused by itself:** it pauses whenever its window loses the focus or is minimised, so nothing happens
  while you are away. Press `P`, `Esc` or Start, or click into the window, to continue.
- **The game stutters in a large window:** the frames are drawn on the CPU, so a smaller window helps on slower
  computers; very large windows are already drawn at a lower resolution and shown enlarged.

### Build it yourself

`crates/game-desktop` is the game as a native program (`anubis-must-paint-the-wall`): a window opened with
[winit](https://github.com/rust-windowing/winit), frames drawn on the CPU with tiny-skia and shown with
[softbuffer](https://github.com/rust-windowing/softbuffer), gamepads and their rumble with
[gilrs](https://gitlab.com/gilrs-project/gilrs). It needs no GPU, OpenGL or browser.

```sh
nix run github:sivizius/anubis-must-paint-the-wall#desktop   # build and play it
nix build .#desktop                                          # the program in result/bin, with a .desktop file and icons
cargo run --profile desktop --package game-desktop           # from a checkout, in `nix develop`
```

`--full-screen` starts in full screen; `--help` lists the controls. Built with Nix, the program finds the X11 and
Wayland libraries it loads at run time through its run path, so it runs straight from the Nix store. Built with
cargo elsewhere, Linux needs `pkg-config`, the ALSA headers (for the sound) and libudev (for the gamepads) to
build, e.g. `sudo apt install pkg-config libasound2-dev libudev-dev`, and at run time the libraries listed above.
macOS needs nothing besides the Rust toolchain; Windows needs the MSVC build tools and the Windows SDK, whose
resource compiler builds the icon into the `.exe`. Release builds on Windows are GUI programs without a console
window; debug builds keep theirs. `tools/package-desktop.sh` packs a build into the release archive (see the
[maintainer handbook](wiki/Maintainer-Handbook.md#desktop-builds)).

Use the `desktop` profile (optimised for speed): the frames are drawn on the CPU, about 7 ms for 1280 × 720 and
15 ms for 1920 × 1080 here. Larger windows are drawn at half the size (or less) and shown enlarged.

The settings are kept in `$XDG_CONFIG_HOME/anubis-must-paint-the-wall` (usually `~/.config/…`) on Linux,
`~/Library/Application Support/anubis-must-paint-the-wall` on macOS and `%APPDATA%\anubis-must-paint-the-wall` on
Windows: `paint.json` (the same JSON as the browser's `localStorage`), and `music`, `effects` and `haptics` (`on` or
`off`).

## Run the browser version from a checkout

```sh
git clone https://github.com/sivizius/anubis-must-paint-the-wall.git
cd anubis-must-paint-the-wall
nix develop                 # the Rust toolchain and everything else
make serve                  # builds the game into dist/ and serves it on http://localhost:8000
```

`PORT=9000 make serve` uses another port. Without `make`: `nix run .` builds and serves it too.

To try it on your phone, serve the built site on your local network (for example
`python3 -m http.server --bind 0.0.0.0 --directory dist`) and open your computer's address from the phone.

## With Nix

The repository is a flake, and also supports classic `nix-build`/`nix-shell`. Both use the nixpkgs revision
pinned in `flake.lock`.

| Command                                                      | What it does                                                   |
| ------------------------------------------------------------ | -------------------------------------------------------------- |
| `nix run github:sivizius/anubis-must-paint-the-wall`         | Build and serve the game on <http://localhost:8000> (`PORT=…`) |
| `nix run github:sivizius/anubis-must-paint-the-wall#desktop` | Build and play the native desktop app                          |
| `nix build` / `nix-build`                                    | Build the site into `result/share/…` (runs fmt, clippy, tests) |
| `nix build .#desktop`                                        | Build the desktop app into `result/bin/`                       |
| `nix develop` / `nix-shell`                                  | Development shell: Rust toolchain, Node.js, make, Chromium, …  |
| `nix flake check`                                            | Build and test                                                 |
| `nix fmt`                                                    | Format the Nix files                                           |

## Host it yourself

Download the site archive (`anubis-must-paint-the-wall-vX.Y.Z.zip`) from the
[latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest), or build it yourself:

```sh
make dist     # builds the game and copies the site into dist/
```

Then copy the files to any static web host. No server-side code is needed; the host only has to serve `.wasm` files
as `application/wasm`, which practically all do.

## Development tools

Only needed if you want to work on the game:

- **The Rust toolchain** with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` (exactly the version
  pinned in `Cargo.toml`) and `wasm-opt`, to build the game.
- **Node.js 22 or newer** for the browser tools and a few tests. No `npm install` is needed.
- **Chromium** for the playtest (`make playtest`). Set `CHROMIUM` if it is not on your `PATH`. The gameplay
  animation (`make gameplay`) needs only the Rust toolchain.

`nix develop` provides all of these.
