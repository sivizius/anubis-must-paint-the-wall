# Anubis MUST Paint the Wall

[![Play now](https://img.shields.io/badge/%E2%96%B6%20play-in%20your%20browser-0284c7)](https://sivizius.github.io/anubis-must-paint-the-wall/)
[![Latest release](https://img.shields.io/github/v/release/sivizius/anubis-must-paint-the-wall?label=release)](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest)
[![Download the desktop app](https://img.shields.io/badge/download-desktop%20app-2e7d32)](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest)
[![Install as a web app](https://img.shields.io/badge/install-as%20a%20web%20app-5a0fc8?logo=pwa&logoColor=white)](INSTALL.md#install-it-as-a-web-app)
[![CI](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/ci.yml/badge.svg)](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/ci.yml)
[![Deploy](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/pages.yml/badge.svg)](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/pages.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://sivizius.github.io/anubis-must-paint-the-wall/coverage/badge.json)](https://sivizius.github.io/anubis-must-paint-the-wall/coverage/)
[![Licence: EUPL-1.2](https://img.shields.io/badge/licence-EUPL--1.2-003399)](LICENSE)
[![Nix flake](https://img.shields.io/badge/nix-flake-5277C3?logo=nixos&logoColor=white)](flake.nix)
[![Made with Rust](https://img.shields.io/badge/made%20with-Rust-dea584?logo=rust&logoColor=white)](docs/adr/0002-native-desktop.md)
[![Dependencies: licence-checked](https://img.shields.io/badge/dependencies-licence--checked-brightgreen)](deny.toml)

![Gameplay: Anubis paints the trans pride flag onto the wall from the ladder, refills his brush and carries the cat back to its bed](https://sivizius.github.io/anubis-must-paint-the-wall/gameplay.webp)

Anubis has one job: paint the whole wall, in ancient Egypt, before the day is over. By default he paints it as a
**trans pride flag**: light blue, pink, white, pink, light blue. The brush picks the right colour for each stripe
by itself. You can also pick a single colour, or any colour you like. The ladder helps him reach the top, the bucket
refills his brush, and the cat keeps trying to knock the bucket over.

There is no countdown: watch the sky through the windows. The sun rises over the pyramids, crosses the sky and sets
behind the sphinx; when the moon is up and the night is complete, the day is over. A day lasts about five minutes.

## Play

- **In your browser:** [play it now](https://sivizius.github.io/anubis-must-paint-the-wall/), on a computer, phone or
  tablet. Nothing to install; [install it as a web app](INSTALL.md#install-it-as-a-web-app) to play offline.
- **As a desktop app:** a native program with a window of its own, no browser needed. Download it from the
  [latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest), unpack it and start it:

  | System                                     | Download                             |
  | ------------------------------------------ | ------------------------------------ |
  | Linux, x86_64 (glibc 2.35 or newer)        | `…-x86_64-unknown-linux-gnu.tar.gz`  |
  | Linux, 64-bit ARM (glibc 2.35 or newer)    | `…-aarch64-unknown-linux-gnu.tar.gz` |
  | Windows 10 or 11, x86_64                   | `…-x86_64-pc-windows-msvc.zip`       |
  | macOS 11 or later, Apple silicon and Intel | `…-universal-apple-darwin.zip`       |

  The programs are not signed by Microsoft or notarised by Apple, so Windows and macOS ask once before starting
  them: [INSTALL.md](INSTALL.md#desktop-app) shows what to click.
- **With Nix** (Linux and macOS): `nix run github:sivizius/anubis-must-paint-the-wall#desktop`.

Both play the same game with the same controls, music and sound effects. The desktop app also switches to full
screen with `F11`, pauses when its window loses the focus, keeps your paint and switches in your configuration
directory, and its **Share** copies the line and the link to the clipboard.

## How to play

- Paint the whole wall before nightfall to win.
- Paint the wall with the brush. Painting uses up the brush's paint; refill it by standing next to the bucket.
- The windows don't need paint, and nothing gets painted behind the ladder, so you'll have to move the ladder
  to finish the wall.
- Stand next to the ladder and hold **Paint** to grab it, then walk to carry it along.
- Every now and then the cat wakes up and heads for the bucket. Walk into it to pick it up, and carry it back to
  its bed before it knocks the bucket over. Hold it for half a minute and Anubis sits down to pet it; move to get
  going again.
- Choose the paint with the swatches in the top right corner: the trans pride flag, a single colour, or **+** for
  any colour you like. Painting over a different colour uses up paint, too. The game remembers your choice.

## Controls

| Action                  | Keyboard               | Mouse                                  | Touch                                   | Gamepad             |
| ----------------------- | ---------------------- | -------------------------------------- | --------------------------------------- | ------------------- |
| Move / climb            | `WASD` or arrows       | Hold the button on the spot to walk to | D-pad                                   | Left stick or d-pad |
| Paint / grab the ladder | `Space`                | Holding the button also paints         | **Paint** button                        | A or right trigger  |
| Choose the paint        | `C` / `Shift`+`C`      | Click a swatch (top right)             | Tap a swatch                            | Shoulder buttons    |
| Restart after the end   | `Space`                | Click the button                       | **Paint** button                        | A or Start          |
| Share the result        | `S` (after the end)    | Click **Share**                        | Tap **Share**                           |                     |
| Pause / continue        | `P` or `Esc`           | Click anywhere to continue             | **Pause** button, or tap to continue    | Start               |
| Full screen             | `F` (app: also `F11`)  |                                        | **Full screen** button                  |                     |
| Music on / off          | `M`, or the media keys | Click ♫ (left margin)                  | Tap ♫                                   | Back (Select, View) |
| Sound effects on / off  | `N`                    | Click the speaker (left margin)        | Tap the speaker                         | Y                   |
| Vibration / rumble      | `V`                    | Click the phone (left margin)          | Tap the phone                           |                     |
| Credits                 | `I`                    | Click **i** (left margin)              | Tap **i**                               |                     |

On phones, landscape gives the biggest view: the **Full screen** button hides the browser's address bar and turns the
game sideways where the browser allows it. iPhones only allow full screen for videos, so there the button is missing;
[install the game](INSTALL.md#install-it-as-a-web-app) to play it in full screen.

**Share** on the end screen opens your device's share sheet with a line about your day and a picture of the wall;
where there is no share sheet, it copies the line and the link to the clipboard.

The game has music and sound effects; browsers only allow them after your first key press, click or tap. The game
remembers whether you switched them off. In the browser, your system's media controls (media keys, the lock screen)
show the melody playing, and play and pause switch the music on and off; the game goes on either way.

Gamepads work in both versions, with the same buttons; they rumble while Anubis carries or pets the cat (`V` switches
that off). The browser only sees a gamepad once you have pressed one of its buttons; the desktop app finds it when it
is plugged in.

## Running it locally

The game is written in Rust. In the browser it runs as WebAssembly: a handful of static files, nothing to install
for players. To run the browser version locally, serve it over HTTP (browsers don't load WebAssembly from files
opened directly):

```sh
nix run github:sivizius/anubis-must-paint-the-wall   # build and serve it, on http://localhost:8000
make serve                                           # the same from a checkout, in `nix develop`
cargo run --profile desktop --package game-desktop   # the desktop app from a checkout, in `nix develop`
```

See [INSTALL.md](INSTALL.md) for all the ways to run, build and host it. The
[wiki](https://github.com/sivizius/anubis-must-paint-the-wall/wiki) has a player guide with a strategy, background on
the ancient Egyptian setting, an FAQ and a maintainer handbook.

## Development

```sh
nix develop       # or: nix-shell: the Rust toolchain and everything else
make dev          # rebuild on every change (about half a second), play on http://localhost:8001
make serve        # build the release version and play it on http://localhost:8000
make rust-test    # formatting, clippy and the Rust tests, quickly
make ci           # every check, as CI runs them
make              # list all targets
```

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first. Found a security problem?
See [SECURITY.md](SECURITY.md).

## Credits

The music is synthesised in the game from melodies transcribed by hand from public-domain notation; the sounds are
public-domain or CC0 recordings. No licence requires attribution, but every source is credited; see
[CREDITS.md](CREDITS.md) for the source pages, licences and changes. The game shows the credits, too (`I`).

- **Music:** four Cairo street songs noted by Edward William Lane in *An Account of the Manners and Customs of the
  Modern Egyptians* (1836, Project Gutenberg eBook #70796), and the trumpet theme of the Triumphal March from
  Giuseppe Verdi's *Aida* (1871, after the piano arrangement by Edwin Vaile McIntyre, 1903); public domain.
- **Cat sounds** from Wikimedia Commons: meows by freemaster2, George Miquilena and Tsester (CC0 1.0) and by
  Heismark (public domain); the purr by Insanejeff (public domain).
- **Sound effects** by Kenney ([www.kenney.nl](https://www.kenney.nl)), from *Impact Sounds* and *RPG Audio*, CC0 1.0.
- **Font** of the desktop app: Noto Sans by the Noto Project Authors, under the SIL Open Font License 1.1
  ([`OFL.txt`](crates/game-render-skia/fonts/OFL.txt)).

## Licence

Licensed under the [European Union Public Licence v1.2](LICENSE) (EUPL-1.2).
