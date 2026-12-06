# The game, compiled from Rust to WebAssembly, as a static site plus a launcher.
# Building it also checks formatting, clippy and the Rust tests, and the size
# budget of the .wasm (see docs/adr/0001-rust-wasm.md).
{
  lib,
  stdenv,
  rustPlatform,
  cargo,
  rustc,
  clippy,
  rustfmt,
  lld,
  wasm-bindgen-cli,
  binaryen,
  python3,
  runtimeShell,
}:

let
  # The .wasm may not grow beyond this, after wasm-opt.
  sizeBudget = 300 * 1024;
in
stdenv.mkDerivation {
  pname = "anubis-must-paint-the-wall";
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      (lib.fileset.fileFilter (file: file.hasExt "mp3") ../assets/audio)
      (lib.fileset.fileFilter (file: file.hasExt "json") ../assets/music)
    ];
  };

  cargoDeps = rustPlatform.importCargoLock { lockFile = ../Cargo.lock; };

  nativeBuildInputs = [
    rustPlatform.cargoSetupHook
    cargo
    rustc
    clippy
    rustfmt
    lld
    wasm-bindgen-cli
    binaryen
  ];

  buildPhase = ''
    runHook preBuild
    cargo build --offline --release --target wasm32-unknown-unknown --package game-web
    wasm-bindgen --target web --no-typescript --out-dir pkg \
      target/wasm32-unknown-unknown/release/game_web.wasm
    wasm-opt -Oz \
      --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
      --enable-mutable-globals --enable-reference-types --enable-multivalue \
      pkg/game_web_bg.wasm -o pkg/game_web_bg.wasm
    runHook postBuild
  '';

  doCheck = true;
  checkPhase = ''
    runHook preCheck
    cargo fmt --all --check
    cargo clippy --offline --workspace --all-targets -- --deny warnings
    cargo test --offline --workspace
    size=$(stat --format=%s pkg/game_web_bg.wasm)
    echo "game_web_bg.wasm: $size bytes (budget: ${toString sizeBudget})"
    if [ "$size" -gt ${toString sizeBudget} ]; then
      echo "The .wasm is larger than its size budget." >&2
      exit 1
    fi
    runHook postCheck
  '';

  installPhase = ''
    runHook preInstall
    site=$out/share/anubis-must-paint-the-wall
    mkdir -p $site
    cp -r crates/game-web/www/. $site/
    cp pkg/game_web.js pkg/game_web_bg.wasm $site/
    # The recordings and the melodies, loaded by the game once sound is allowed.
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
    runHook postInstall
  '';

  meta = {
    description = "Browser game: Anubis must paint the wall before the cat knocks over the bucket (Rust/WebAssembly)";
    homepage = "https://github.com/sivizius/anubis-must-paint-the-wall";
    license = lib.licenses.eupl12;
    platforms = lib.platforms.all;
    mainProgram = "anubis-must-paint-the-wall";
  };
}
