# Anubis MUST Paint the Wall
#
# The game needs no build step, but here is a Makefile anyway.
# Run `make` or `make help` to see what it can do.

SITE_FILES := index.html game.js style.css manifest.webmanifest sw.js icons
DIST       := dist
PORT       ?= 8000
NODE       ?= node
PYTHON     ?= python3

.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help
	@echo "Usage: make <target>"
	@echo
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "} {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

.PHONY: serve
serve: ## Serve the game on http://localhost:8000 (PORT=... for another port)
	@echo "Anubis is waiting at http://localhost:$(PORT)/"
	$(PYTHON) -m http.server $(PORT) --bind 127.0.0.1

.PHONY: test
test: ## Run the test suite
	$(NODE) --test test/*.test.mjs

.PHONY: check
check: ## Syntax-check the game and run the tests
	$(NODE) --check game.js
	$(MAKE) --no-print-directory test

.PHONY: dist
dist: ## Copy the playable site into dist/
	rm -rf $(DIST)
	mkdir -p $(DIST)
	cp -r $(SITE_FILES) $(DIST)/
	touch $(DIST)/.nojekyll

.PHONY: gif
gif: ## Record dist/gameplay.gif (needs Chromium and ImageMagick)
	$(NODE) tools/record-gameplay.mjs

.PHONY: wasm
wasm: ## Build the Rust/WebAssembly version into dist/rust/
	cargo build --release --target wasm32-unknown-unknown --package game-web
	wasm-bindgen --target web --no-typescript --out-dir $(DIST)/rust \
		target/wasm32-unknown-unknown/release/game_web.wasm
	cp crates/game-web/www/index.html crates/game-web/www/sw.js style.css manifest.webmanifest $(DIST)/rust/
	cp -r icons $(DIST)/rust/

.PHONY: rust-test
rust-test: ## Check formatting and lints, and run the Rust tests
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- --deny warnings
	cargo test --workspace

.PHONY: playtest
playtest: ## Check that an automated player finishes before nightfall (needs Chromium)
	$(NODE) tools/playtest.mjs 8 --check

# The Rust version's site, from `nix build .#wasm` (cached by Nix, so cheap when
# nothing changed), linked here rather than to result/ so other builds keep theirs.
RUST_SITE_LINK := result-wasm
RUST_SITE      := $(RUST_SITE_LINK)/share/anubis-must-paint-the-wall-wasm

.PHONY: rust-site
rust-site: ## Build the Rust version's site with Nix (into result-wasm/)
	nix build .#wasm --out-link $(RUST_SITE_LINK)

.PHONY: parity
# Not part of `make ci`: it found three accepted differences (see the comment at the top of tools/parity.mjs).
parity: rust-site ## Compare the Rust version's gameplay with the JavaScript one (needs Chromium)
	$(NODE) tools/parity.mjs --rust-site $(RUST_SITE)

.PHONY: playtest-rust
playtest-rust: rust-site ## The playtest's check on the Rust version (needs Chromium)
	$(NODE) tools/playtest.mjs 8 --check --version rust --rust-site $(RUST_SITE)

# Every check CI runs, locally and all at once: the parts are independent, and
# Nix and cargo build in parallel by themselves.
NIX_PARALLEL := --max-jobs auto --cores 0
CI_CHECKS := ci-flake ci-classic ci-licences ci-gif ci-playtest ci-playtest-rust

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

ci-gif:
	nix develop --command $(MAKE) --no-print-directory gif

ci-playtest:
	nix develop --command $(MAKE) --no-print-directory playtest

# One make for both, so that the Rust version's site is built once.
ci-playtest-rust:
	nix develop --command $(MAKE) --no-print-directory playtest-rust

.PHONY: clean
clean: ## Remove build output
	rm -rf $(DIST) result $(RUST_SITE_LINK)

.PHONY: paint
paint: ## Paint the wall (it's what Anubis must do)
	@for i in 1 2 3 4 5; do printf '\033[44m%40s\033[0m\n' ''; done
	@echo "The wall has been painted. The cat is unimpressed."
