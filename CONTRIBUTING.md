# Contributing

Thanks for wanting to help Anubis paint the wall! Bug reports, ideas and pull requests are all welcome.

## Reporting bugs and suggesting features

Please use the [issue templates](https://github.com/sivizius/anubis-must-paint-the-wall/issues/new/choose).
For bugs, mention your browser and device and whether you played with keyboard, mouse or touch.

Security problems go into public issues too, with the *Security problem* template; see [SECURITY.md](SECURITY.md).

## Setting up

You need Node.js 22 or newer for the tests, and nothing else. With Nix, `nix develop` (or `nix-shell`)
gives you everything, including the tools for recording the gameplay GIF.

```sh
make serve    # play your local version on http://localhost:8000
make check    # syntax check and tests; run this before every pull request
```

See [INSTALL.md](INSTALL.md) for more ways to run the game.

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

| Path                                      | What it is                                                      |
| ----------------------------------------- | --------------------------------------------------------------- |
| `index.html`, `style.css`                 | Page layout, including the on-screen touch controls             |
| `manifest.webmanifest`, `sw.js`, `icons/` | Web app: manifest, offline service worker, icons                |
| `game.js`                                 | The whole game: configuration, state, input, update and drawing |
| `test/`                                   | Tests (Node's built-in test runner, with a fake browser)        |
| `tools/record-gameplay.mjs`               | Records the README's gameplay GIF in headless Chromium          |
| `tools/playtest.mjs`                      | Automated player; checks that a day is long enough to finish    |
| `tools/parity.mjs`                        | Parity check: the same scenarios on the JS and Rust versions    |
| `tools/game-driver.mjs`                   | Lets the tools drive either version (`--version js\|rust`)      |
| `flake.nix`, `nix/`, `*.nix`              | Nix packaging and development shell                             |
| `.github/`                                | CI, GitHub Pages deployment and issue/PR templates              |
| `wiki/`                                   | The GitHub wiki; published by a workflow, so edit it here       |
| `Cargo.toml`, `crates/`                   | The Rust rewrite: `game-core`, `game-render`, `game-web`        |
| `docs/adr/`                               | Architecture decision records                                   |

## Guidelines

- **No build step for players.** The published game is plain static files that need nothing installed. The
  JavaScript version keeps working by opening `index.html`. The Rust/WebAssembly rewrite (v1.1.0, see
  [ADR 0001](docs/adr/0001-rust-wasm.md)) needs a build, which Nix and CI do; its dependencies must have licences
  compatible with the EUPL-1.2 (`cargo deny check`).
- **Readable code.** Use descriptive names, small functions, and named constants for numbers that mean
  something. Tuning values go into `CFG` at the top of `game.js`.
- **Style:** 2 spaces, double quotes, semicolons, `const` by default. `.editorconfig` covers the basics.
- **British English** for all text: documentation, in-game text, comments, commit messages and pull requests
  (colour, licence, behaviour, centre). Identifiers and web APIs keep their own spelling (`color`, `center`).
- **Desktop and mobile.** Check that changes to controls or layout work with keyboard, mouse and touch,
  in landscape and portrait.
- **Difficulty:** `make ci` runs `make playtest`: an automated player must finish the wall before nightfall. If a
  change makes that fail, the game got harder; adjust `CFG.dayLength` (measure with `node tools/playtest.mjs`).
- **Tests:** add or update tests in `test/` for gameplay changes. The harness in `test/harness.mjs` runs
  the real `game.js` with simulated time and input.
- **Gameplay GIF:** the deployment records it from the scripted demo in `tools/record-gameplay.mjs` and
  publishes it with the game. If a change breaks the demo, update the demo; `make gif` records it locally.
- **Changelog:** add a line to [CHANGELOG.md](CHANGELOG.md) under *Unreleased*.

## Pull requests

1. Fork the repository and create a branch for your change.
2. Keep pull requests focused: one fix or feature per pull request.
3. Write commit messages in the imperative mood ("Add …", "Fix …"), with a short summary line.
4. Run `make ci` before asking for a merge.
5. Fill in the pull request template.

`make ci` runs every check locally, in the same pinned Nix environment as GitHub: the tests, the hooks, the Rust
build with clippy and the size budget, the licences, the GIF and the playtest. GitHub runs the same checks for every
release, not for every pull request. For quick feedback, `make check` runs only the JavaScript tests.

## Licence

The project is licensed under the [EUPL-1.2](LICENSE). By contributing, you agree that your contributions
are licensed under the same licence.
