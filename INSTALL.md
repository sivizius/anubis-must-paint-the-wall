# Installing and running

Anubis MUST Paint the Wall is written in Rust and runs in the browser as WebAssembly. The published game is a
static site: a page, the compiled game (`game_web_bg.wasm` with its JavaScript glue), styles, a web app manifest, a
service worker for offline play, and icons. Players need nothing installed. It must be served over HTTP: browsers
don't load WebAssembly from files opened directly (`file://`).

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

## Run from a checkout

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

| Command                                              | What it does                                                   |
| ---------------------------------------------------- | -------------------------------------------------------------- |
| `nix run github:sivizius/anubis-must-paint-the-wall` | Build and serve the game on <http://localhost:8000> (`PORT=…`) |
| `nix build` / `nix-build`                            | Build the site into `result/share/…` (runs fmt, clippy, tests) |
| `nix develop` / `nix-shell`                          | Development shell: Rust toolchain, Node.js, make, Chromium, …  |
| `nix flake check`                                    | Build and test                                                 |
| `nix fmt`                                            | Format the Nix files                                           |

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
