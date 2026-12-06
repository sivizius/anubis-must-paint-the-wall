# The Rust workspace, built with crane (https://github.com/ipetkov/crane).
#
# The dependencies are built once, as their own derivations, and cached by Nix:
# a change to our code only rebuilds our three crates (about 4 s instead of
# about 30 s per profile, see issue #79). The checks (formatting, clippy, the
# tests) are separate derivations, so `nix flake check` runs them in parallel
# and caches each one on its own.
{
  lib,
  craneLib,
  lld,
  wasm-bindgen-cli,
  binaryen,
  python3,
  runtimeShell,
  stdenv,
  pkg-config,
  alsa-lib,
}:

let
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;

  # The melodies, which `game-audio` builds in, and the recordings, which
  # `game-audio-native` builds in (the site serves both).
  recordings = lib.fileset.fileFilter (file: file.hasExt "mp3") ../assets/audio;
  melodies = lib.fileset.fileFilter (file: file.hasExt "json") ../assets/music;

  # What cargo needs, and nothing else: changes to the page, the docs or the
  # tools don't rebuild any Rust.
  cargoSource = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      (lib.fileset.difference ../crates ../crates/game-web/www)
      recordings
      melodies
    ];
  };

  # The site additionally needs the page.
  siteSource = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      recordings
      melodies
    ];
  };

  common = {
    pname = "anubis-must-paint-the-wall";
    inherit version;
    src = cargoSource;
    strictDeps = true;
  };

  # The game for the browser: WebAssembly, in the release profile (small).
  wasmArgs = common // {
    CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
    CARGO_PROFILE = "release";
    cargoExtraArgs = "--package game-web";
    doCheck = false;
    nativeBuildInputs = [ lld ];
  };

  # Checks run natively, in the dev profile: much faster to compile.
  hostArgs = common // {
    CARGO_PROFILE = "dev";
    cargoExtraArgs = "--workspace";
    # The native sound plays through ALSA on Linux.
    nativeBuildInputs = lib.optional stdenv.hostPlatform.isLinux pkg-config;
    buildInputs = lib.optional stdenv.hostPlatform.isLinux alsa-lib;
  };

  wasmDependencies = craneLib.buildDepsOnly wasmArgs;
  hostDependencies = craneLib.buildDepsOnly hostArgs;

  # The .wasm may not grow beyond this, after wasm-opt.
  sizeBudget = 300 * 1024;

  site = craneLib.mkCargoDerivation (
    wasmArgs
    // {
      src = siteSource;
      cargoArtifacts = wasmDependencies;
      doInstallCargoArtifacts = false;
      nativeBuildInputs = [
        lld
        wasm-bindgen-cli
        binaryen
      ];

      buildPhaseCargoCommand = ''
        cargo build --profile release --target wasm32-unknown-unknown --package game-web
        wasm-bindgen --target web --no-typescript --out-dir pkg \
          target/wasm32-unknown-unknown/release/game_web.wasm
        wasm-opt -Oz \
          --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
          --enable-mutable-globals --enable-reference-types --enable-multivalue \
          pkg/game_web_bg.wasm -o pkg/game_web_bg.wasm
        size=$(stat --format=%s pkg/game_web_bg.wasm)
        echo "game_web_bg.wasm: $size bytes (budget: ${toString sizeBudget})"
        if [ "$size" -gt ${toString sizeBudget} ]; then
          echo "The .wasm is larger than its size budget." >&2
          exit 1
        fi
      '';

      installPhaseCommand = ''
        site=$out/share/anubis-must-paint-the-wall
        mkdir -p $site
        cp -r crates/game-web/www/. $site/
        cp pkg/game_web.js pkg/game_web_bg.wasm $site/
        mkdir -p $site/audio $site/music
        cp assets/audio/*.mp3 $site/audio/
        cp assets/music/*.json $site/music/

        # A small launcher that serves the site locally (browsers don't load WebAssembly from file://).
        mkdir -p $out/bin
        cat > $out/bin/anubis-must-paint-the-wall <<'EOF'
        #!${runtimeShell}
        port="''${PORT:-8000}"
        echo "Anubis is waiting at http://localhost:$port/"
        exec ${lib.getExe python3} -m http.server "$port" --bind 127.0.0.1 --directory "@site@"
        EOF
        substituteInPlace $out/bin/anubis-must-paint-the-wall --replace-fail "@site@" "$site"
        chmod +x $out/bin/anubis-must-paint-the-wall
      '';

      meta = {
        description = "Browser game: Anubis must paint the wall before the cat knocks over the bucket (Rust/WebAssembly)";
        homepage = "https://github.com/sivizius/anubis-must-paint-the-wall";
        license = lib.licenses.eupl12;
        platforms = lib.platforms.all;
        mainProgram = "anubis-must-paint-the-wall";
      };
    }
  );
in
{
  inherit site;

  checks = {
    fmt = craneLib.cargoFmt common;
    clippy = craneLib.cargoClippy (
      hostArgs
      // {
        cargoArtifacts = hostDependencies;
        cargoClippyExtraArgs = "--all-targets -- --deny warnings";
      }
    );
    tests = craneLib.cargoTest (hostArgs // { cargoArtifacts = hostDependencies; });
  };
}
