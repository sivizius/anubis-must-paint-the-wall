# Anubis MUST Paint the Wall
#
# The game is written in Rust and compiled to WebAssembly; Nix builds it.
# Run `make` or `make help` to see what you can do.

DIST   := dist
PORT   ?= 8000
NODE   ?= node
PYTHON ?= python3

# The built site, from `nix build` (cached by Nix, so cheap when nothing changed),
# linked here rather than to result/ so other builds keep theirs.
SITE_LINK := result-site
SITE      := $(SITE_LINK)/share/anubis-must-paint-the-wall

.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help
	@echo "Usage: make <target>"
	@echo
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "} {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

.PHONY: site
site: ## Build the game with Nix (incl. the size check; `nix flake check` runs fmt, clippy, tests)
	nix build --out-link $(SITE_LINK)

.PHONY: dist
dist: site ## Copy the playable site into dist/
	rm -rf $(DIST)
	cp -r $(SITE) $(DIST)
	chmod -R u+w $(DIST)
	touch $(DIST)/.nojekyll

.PHONY: serve
serve: dist ## Build the game and serve it on http://localhost:8000 (PORT=... for another port)
	@echo "Anubis is waiting at http://localhost:$(PORT)/"
	$(PYTHON) -m http.server $(PORT) --bind 127.0.0.1 --directory $(DIST)

# The local development loop: rebuilt on every change in about half a second
# (the `fast` profile: optimised, but incremental and without LTO), served on
# its own port, and without the service worker, whose cache would otherwise
# show the previous build after a reload.
DEV_SITE := dist-dev
DEV_PORT ?= 8001
DEV_WASM := target/wasm32-unknown-unknown/fast/game_web.wasm

.PHONY: dev dev-build
dev: dev-build ## Rebuild on every change and serve on http://localhost:8001 (reload the page to see it)
	@echo "Anubis is waiting at http://localhost:$(DEV_PORT)/ (rebuilt on every change)"
	@$(PYTHON) -m http.server $(DEV_PORT) --bind 127.0.0.1 --directory $(DEV_SITE) > /dev/null 2>&1 & \
		server=$$!; trap "kill $$server" EXIT INT TERM; \
		watchexec --postpone --watch crates --watch assets --exts rs,toml,html,css,js,json,mp3,svg,png,webmanifest \
			-- $(MAKE) --no-print-directory dev-build

dev-build:
	cargo build --profile fast --target wasm32-unknown-unknown --package game-web
	mkdir -p $(DEV_SITE)/audio $(DEV_SITE)/music
	wasm-bindgen --target web --no-typescript --out-dir $(DEV_SITE) $(DEV_WASM)
	cp -r crates/game-web/www/. $(DEV_SITE)/
	rm -f $(DEV_SITE)/sw.js
	cp assets/audio/*.mp3 $(DEV_SITE)/audio/
	cp assets/music/*.json $(DEV_SITE)/music/

# A new worktree starts with an empty target/, so its first build compiles every
# dependency again (about 30 s per profile). Copying the target/ of another
# checkout fixes that: cargo reuses the dependencies (only our crates rebuild),
# and on file systems with reflinks the copy takes no time or space.
SEED ?= $(firstword $(filter-out $(CURDIR),$(shell git worktree list --porcelain | sed -n 's/^worktree //p')))

.PHONY: seed-target
seed-target: ## Start target/ from another checkout's (SEED=dir, default: the main worktree)
	@test -d target && echo "target/ exists already" || cp -a --reflink=auto $(SEED)/target target
	@# The coverage data belongs to the other checkout's sources and would skew this one's report.
	@rm -rf target/llvm-cov-target target/coverage

.PHONY: warm-target
warm-target: ## Build the dependencies for every profile, so seeded worktrees start warm
	cargo build --profile release --target wasm32-unknown-unknown --package game-web
	cargo build --profile fast --target wasm32-unknown-unknown --package game-web
	cargo clippy --workspace --all-targets
	cargo test --workspace --no-run

.PHONY: rust-test
rust-test: ## Check formatting and lints, and run the Rust tests (quick, without Nix)
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- --deny warnings
	cargo test --workspace

.PHONY: test
test: ## Run the tests of the site and the tools
	$(NODE) --test test/*.test.mjs

.PHONY: check
check: ## Syntax-check the tools and run their tests
	for file in tools/*.mjs; do $(NODE) --check "$$file" || exit 1; done
	$(MAKE) --no-print-directory test

# The README's gameplay animation (#69): the scripted demo in
# crates/gameplay-recorder, drawn on tiny-skia and encoded as animated, lossless
# WebP, all in Rust. FPS=60 or WIDTH=800 for another frame rate or size.
FPS   ?= 30
WIDTH ?= 640

.PHONY: gameplay gif
gameplay: ## Record the gameplay animation into dist/gameplay.webp (FPS=..., WIDTH=...)
	cargo run --release --package gameplay-recorder -- $(DIST)/gameplay.webp --fps $(FPS) --width $(WIDTH)

gif: gameplay

.PHONY: demo-check
demo-check: ## Check that the animation's scripted demo still plays to its end (quick, no drawing)
	cargo run --release --package gameplay-recorder -- --check

.PHONY: playtest
playtest: site ## Check that an automated player finishes before nightfall (needs Chromium)
	$(NODE) tools/playtest.mjs 8 --check --site $(SITE)

# Code coverage (#59, #61), measured with cargo-llvm-cov: the workspace's tests
# run natively, and every line they run is counted. The report marks each line
# as covered or not; the deployment publishes it at /coverage/.
COVERAGE := target/coverage

# Never below this line coverage, in per cent: the coverage measured when the
# threshold was last raised, rounded down. Raise it whenever the coverage
# improves (see CONTRIBUTING.md), never lower it.
COVERAGE_MIN := 91

# Not measured: the browser glue in game-web, which only runs in a browser, as
# it calls web-sys and js-sys at run time (natively these panic), and so has no
# tests. Its logic lives in files that are measured (input/, crates/game-audio,
# …). Files that mix glue with tested logic (canvas.rs, page.rs, debug.rs, …) are
# measured, glue and all. Likewise the window and gamepad glue of game-desktop,
# which needs a display and devices; its logic (app.rs, input/, haptics.rs, …)
# is measured. The lists are documented in CONTRIBUTING.md.
COVERAGE_GLUE := app events force_touch full_screen js lib share storage \
	audio/effects audio/instruments audio/library audio/media_session audio/mod audio/music \
	audio/output audio/settings \
	device/mod device/vibration device/wake_lock
space := $(subst ,, )
# Not measured either: the GPU glue in game-render-gpu (renderer.rs), which needs a
# GPU or a software renderer that CI doesn't have (#65). The canvas it draws, the
# paths, paints and text are measured; the screenshot tests that run it on a GPU
# are ignored by default (see docs/gpu-rendering.md).
COVERAGE_GPU := crates/game-render-gpu/src/renderer\.rs$$
COVERAGE_DESKTOP_GLUE := main window devices
COVERAGE_IGNORE := crates/game-web/src/($(subst $(space),|,$(strip $(COVERAGE_GLUE))))\.rs$$|crates/game-desktop/src/($(subst $(space),|,$(strip $(COVERAGE_DESKTOP_GLUE))))\.rs$$|$(COVERAGE_GPU)
COVERAGE_REPORT := cargo llvm-cov report --ignore-filename-regex '$(COVERAGE_IGNORE)'

.PHONY: coverage
coverage: ## Measure the Rust tests' coverage: report in target/coverage/html, fails below the threshold
	cargo llvm-cov --workspace --no-report
	$(COVERAGE_REPORT) --html --output-dir $(COVERAGE)
	$(COVERAGE_REPORT) --lcov --output-path $(COVERAGE)/lcov.info
	$(COVERAGE_REPORT) --json --summary-only --output-path $(COVERAGE)/summary.json
	@$(NODE) tools/coverage.mjs $(COVERAGE)/summary.json --table $(COVERAGE)/summary.md --badge $(COVERAGE)/badge.json
	@echo "Report: $(COVERAGE)/html/index.html"
	@$(COVERAGE_REPORT) --summary-only --fail-under-lines $(COVERAGE_MIN) > /dev/null \
		|| { echo "The line coverage is below $(COVERAGE_MIN) %." >&2; exit 1; }

# Every check CI runs, locally and all at once: the parts are independent, and
# Nix and cargo build in parallel by themselves.
NIX_PARALLEL := --max-jobs auto --cores 0
CI_CHECKS := ci-flake ci-classic ci-licences ci-tools ci-browser ci-coverage

.PHONY: ci $(CI_CHECKS)
ci: ## Run every check CI runs, locally and in parallel (use before merging)
	@$(MAKE) --no-print-directory --jobs --output-sync=target $(CI_CHECKS)
	@echo "All checks passed."

ci-flake:
	nix flake check $(NIX_PARALLEL)

ci-classic:
	nix-build --no-out-link $(NIX_PARALLEL)

ci-licences:
	nix develop --command cargo deny check
	nix develop --command $(MAKE) --no-print-directory third-party-licences ABOUT_FLAGS=--offline

ci-tools:
	nix develop --command $(MAKE) --no-print-directory check

# The gameplay animation itself is recorded by the deployment and the releases;
# its demo is checked by the Rust tests (`ci-flake`), as part of the recorder's.
ci-browser:
	nix develop --command $(MAKE) --no-print-directory playtest

# The instrumented build has its own target directory, target/llvm-cov-target.
ci-coverage:
	nix develop --command $(MAKE) --no-print-directory coverage

# The licences of the Rust crates built into the desktop app, with their texts, for
# its release archives (tools/package-desktop.sh): on every platform it is built
# for (about.toml). cargo-about reads them from the crates, and fetches those
# missing from a crate's package from its repository. `make ci` checks it offline
# (ABOUT_FLAGS=--offline), from the crates' own licence files only.
THIRD_PARTY_LICENCES := target/THIRD-PARTY-LICENCES.txt
ABOUT_FLAGS ?= --locked

.PHONY: third-party-licences
third-party-licences: ## List the desktop app's Rust crates and their licences in target/THIRD-PARTY-LICENCES.txt
	@mkdir -p $(dir $(THIRD_PARTY_LICENCES))
	cargo about generate $(ABOUT_FLAGS) --fail --config about.toml --manifest-path crates/game-desktop/Cargo.toml \
		--output-file $(THIRD_PARTY_LICENCES) tools/third-party-licences.hbs
	@echo "$(THIRD_PARTY_LICENCES): $$(grep -c '^- ' $(THIRD_PARTY_LICENCES)) crates"

.PHONY: clean
clean: ## Remove build output
	rm -rf $(DIST) $(DEV_SITE) result $(SITE_LINK) target

.PHONY: paint
paint: ## Paint the wall (it's what Anubis must do)
	@for i in 1 2 3 4 5; do printf '\033[44m%40s\033[0m\n' ''; done
	@echo "The wall has been painted. The cat is unimpressed."
