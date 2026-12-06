# Installing and running

Anubis MUST Paint the Wall is a static web page: `index.html`, `game.js` and `style.css`, plus a web app
manifest, a service worker (`sw.js`) for offline play, and icons. There is nothing to compile, and it has no
runtime dependencies.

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

## Preview the Rust version

The game is being rewritten in Rust, compiled to WebAssembly. Its current state is published as a preview at
<https://sivizius.github.io/anubis-must-paint-the-wall/rust/>. To build it yourself: `nix build .#wasm`, or
`make wasm` in `nix develop` (it then needs a local web server, e.g. `make serve`, as browsers don't load
WebAssembly from `file://`).

## Run from a checkout

```sh
git clone https://github.com/sivizius/anubis-must-paint-the-wall.git
cd anubis-must-paint-the-wall
```

Then either:

- open `index.html` directly in a browser, or
- serve the folder, which is closer to how it runs online:

  ```sh
  make serve                  # http://localhost:8000, PORT=9000 make serve for another port
  python3 -m http.server      # the same without make
  ```

To try it on your phone, serve it on your local network (for example
`python3 -m http.server --bind 0.0.0.0`) and open your computer's address from the phone.

## With Nix

The repository is a flake, and also supports classic `nix-build`/`nix-shell`. Both use the nixpkgs revision
pinned in `flake.lock`.

| Command                                              | What it does                                                |
| ---------------------------------------------------- | ----------------------------------------------------------- |
| `nix run github:sivizius/anubis-must-paint-the-wall` | Serve the game on <http://localhost:8000> (`PORT=…`)        |
| `nix build` / `nix-build`                            | Build the site into `result/share/…` (runs tests)           |
| `nix develop` / `nix-shell`                          | Development shell with Node.js, make, ImageMagick, Chromium |
| `nix flake check`                                    | Build and test                                              |
| `nix fmt`                                            | Format the Nix files                                        |

## Host it yourself

Download the site archive (`anubis-must-paint-the-wall-vX.Y.Z.zip`) from the
[latest release](https://github.com/sivizius/anubis-must-paint-the-wall/releases/latest), or build it yourself:

```sh
make dist     # copies the page, game, styles, web app manifest, service worker and icons into dist/
```

Then copy the files to any static web host.

and upload `dist/`. No server-side code or special configuration is needed.

## Development tools

Only needed if you want to work on the game:

- **Node.js 22 or newer** for the test suite (`make test` or `npm test`). No `npm install` is needed;
  the tests use Node's built-in test runner.
- **Chromium and ImageMagick** to re-record the gameplay GIF (`make gif`). Set `CHROMIUM` or `MAGICK` if
  they are not on your `PATH`.

`nix develop` provides all of these.
