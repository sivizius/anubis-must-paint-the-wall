# Anubis MUST Paint the Wall

[![Play now](https://img.shields.io/badge/%E2%96%B6%20play-in%20your%20browser-0284c7)](https://sivizius.github.io/anubis-must-paint-the-wall/)
[![CI](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/ci.yml/badge.svg)](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/ci.yml)
[![Deploy](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/pages.yml/badge.svg)](https://github.com/sivizius/anubis-must-paint-the-wall/actions/workflows/pages.yml)
[![License: EUPL-1.2](https://img.shields.io/badge/license-EUPL--1.2-003399)](LICENSE)
[![Nix flake](https://img.shields.io/badge/nix-flake-5277C3?logo=nixos&logoColor=white)](flake.nix)
[![Vanilla JS](https://img.shields.io/badge/made%20with-vanilla%20JS-f7df1e?logo=javascript&logoColor=black)](game.js)
[![Dependencies: 0](https://img.shields.io/badge/dependencies-0-brightgreen)](package.json)
[![Paints: trans pride flag](https://img.shields.io/badge/paints-trans%20pride%20flag-5bcefa?labelColor=f5a9b8)](#how-to-play)
[![Mobile friendly](https://img.shields.io/badge/mobile-friendly-38bdf8)](#controls)
[![Cats: not allowed near the bucket](https://img.shields.io/badge/cats-not%20allowed%20near%20the%20bucket-b91c1c)](#how-to-play)

![Gameplay: Anubis paints the trans pride flag onto the wall from the ladder, refills his brush and carries the cat back to its bed](docs/gameplay.gif)

Anubis has one job: paint the whole wall. By default he paints it as a **trans pride flag**: light blue, pink,
white, pink, light blue. The brush picks the right colour for each stripe by itself. You can also pick a single
colour, or any colour you like. The ladder helps him reach the top, the bucket refills his brush, and the cat
keeps trying to knock the bucket over. Every now and then the cat wakes up and heads for the
bucket. Catch it and carry it back to its bed before it gets there, or it's game over.

**[Play it in your browser](https://sivizius.github.io/anubis-must-paint-the-wall/)**, on desktop or mobile.

## How to play

- Paint the wall with the brush. Painting uses up the brush's paint; refill it by standing next to the bucket.
- The windows don't need paint, and nothing gets painted behind the ladder, so you'll have to move the ladder
  to finish the wall.
- Stand next to the ladder and hold **Paint** to grab it, then walk to carry it along.
- Walk into the cat to pick it up, and drop it off by walking to its bed.
- Choose the paint with the swatches in the top right corner: the trans pride flag, a single colour, or **+** for
  any colour you like. Painting over a different colour uses up paint, too. The game remembers your choice.

## Controls

| Action                   | Keyboard          | Mouse                                    | Touch            |
| ------------------------ | ----------------- | ---------------------------------------- | ---------------- |
| Move / climb             | `WASD` or arrows  | Hold the button on the spot to walk to   | D-pad            |
| Paint / grab the ladder  | `Space`           | Holding the button also paints           | **Paint** button |
| Choose the paint         | `C` / `Shift`+`C` | Click a swatch (top right)               | Tap a swatch     |
| Restart after game over  | `Space`           | Click **Try Again**                      | **Paint** button |

On phones, landscape gives the biggest view.

## Running it locally

The game is three static files with no build step and no dependencies. Open `index.html` in a browser, or:

```sh
make serve        # or: python3 -m http.server
nix run github:sivizius/anubis-must-paint-the-wall
```

See [INSTALL.md](INSTALL.md) for all the ways to run, build and host it.

## Development

```sh
nix develop       # or: nix-shell. Optional; you only need Node.js 22+ for the tests
make test         # run the test suite
make gif          # re-record docs/gameplay.gif
make              # list all targets
```

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first. Found a security problem?
See [SECURITY.md](SECURITY.md).

## License

Licensed under the [European Union Public Licence v1.2](LICENSE) (EUPL-1.2).
