# The Rust workspace, built with crane (https://github.com/ipetkov/crane).
#
# The dependencies are built once, as their own derivations, and cached by Nix:
# a change to our code only rebuilds our three crates (about 4 s instead of
# about 30 s per profile, see issue #79). The checks (formatting, clippy, the
# tests) are separate derivations, so `nix flake check` runs them in parallel
# and caches each one on its own.
{
  lib,
  stdenv,
  craneLib,
  lld,
  wasm-bindgen-cli,
  binaryen,
  python3,
  runtimeShell,
  pkg-config,
  alsa-lib,
  udev,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  libxkbcommon,
  wayland,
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

  # On Linux, the native sound plays through ALSA, and the desktop app's gamepads (gilrs)
  # read devices through libudev.
  nativeLibraries = {
    nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ pkg-config ];
    buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
      alsa-lib
      udev
    ];
  };

  # Checks run natively, in the dev profile: much faster to compile.
  hostArgs =
    common
    // nativeLibraries
    // {
      CARGO_PROFILE = "dev";
      cargoExtraArgs = "--workspace";
    };

  # The desktop app: native, in its own profile (optimised for speed, as it draws on the CPU).
  desktopArgs =
    common
    // nativeLibraries
    // {
      pname = "anubis-must-paint-the-wall-desktop";
      src = desktopSource;
      CARGO_PROFILE = "desktop";
      cargoExtraArgs = "--package game-desktop";
      doCheck = false;
    };

  # The desktop app additionally installs the icon.
  desktopSource = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      (lib.fileset.difference ../crates ../crates/game-web/www)
      ../crates/game-web/www/icons
      recordings
      melodies
    ];
  };

  # Loaded at run time (dlopen) by winit and softbuffer on Linux: X11 or Wayland,
  # whichever the session has. No OpenGL or Vulkan: the frames are drawn on the CPU.
  desktopRuntimeLibraries = [
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
    libxkbcommon
    wayland
  ];

  wasmDependencies = craneLib.buildDepsOnly wasmArgs;
  hostDependencies = craneLib.buildDepsOnly hostArgs;
  desktopDependencies = craneLib.buildDepsOnly desktopArgs;

  desktop = craneLib.buildPackage (
    desktopArgs
    // {
      cargoArtifacts = desktopDependencies;

      postInstall = ''
        install -Dm644 crates/game-desktop/anubis-must-paint-the-wall.desktop \
          $out/share/applications/anubis-must-paint-the-wall.desktop
        install -Dm644 crates/game-web/www/icons/icon.svg \
          $out/share/icons/hicolor/scalable/apps/anubis-must-paint-the-wall.svg
        install -Dm644 crates/game-web/www/icons/icon-512.png \
          $out/share/icons/hicolor/512x512/apps/anubis-must-paint-the-wall.png
      '';

      # The libraries loaded at run time are found through the binary's run path,
      # added after the fixup (which drops entries the linker did not use).
      postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
        patchelf --add-rpath ${lib.makeLibraryPath desktopRuntimeLibraries} \
          $out/bin/anubis-must-paint-the-wall
      '';

      meta = {
        description = "Anubis must paint the wall before the cat knocks over the bucket: the native desktop app";
        homepage = "https://github.com/sivizius/anubis-must-paint-the-wall";
        license = lib.licenses.eupl12;
        platforms = lib.platforms.linux ++ lib.platforms.darwin;
        mainProgram = "anubis-must-paint-the-wall";
      };
    }
  );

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
  inherit site desktop;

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
