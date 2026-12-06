{
  lib,
  mkShell,
  stdenv,
  nodejs,
  python3,
  gnumake,
  chromium,
  cargo,
  rustc,
  clippy,
  rustfmt,
  rust-analyzer,
  lld,
  wasm-bindgen-cli,
  binaryen,
  cargo-deny,
  cargo-about,
  cargo-llvm-cov,
  watchexec,
  pkg-config,
  alsa-lib,
  udev,
  # Pre-commit hooks from git-hooks.nix; only the flake passes these in.
  preCommit ? null,
}:

mkShell {
  packages = [
    nodejs # tests and tools
    python3 # `make serve`
    gnumake
    # The Rust/WebAssembly version
    cargo
    rustc
    clippy
    rustfmt
    rust-analyzer
    lld
    wasm-bindgen-cli
    binaryen
    cargo-deny
    cargo-about # the desktop archives' THIRD-PARTY-LICENCES.txt
    cargo-llvm-cov # `make coverage`
    watchexec # `make dev`: rebuild on every change
  ]
  # On Linux, the native sound plays through ALSA, and the desktop app's gamepads (gilrs)
  # read devices through libudev.
  ++ lib.optionals stdenv.hostPlatform.isLinux [
    pkg-config
    alsa-lib
    udev
  ]
  # Chromium (for `make playtest`) is not packaged for every platform.
  ++ lib.optional (lib.meta.availableOn stdenv.hostPlatform chromium) chromium
  ++ lib.optionals (preCommit != null) preCommit.enabledPackages;

  # `make coverage`: cargo-llvm-cov needs llvm-cov and llvm-profdata from the
  # same LLVM as rustc (rustup's llvm-tools-preview, which Nix doesn't have).
  LLVM_COV = "${rustc.llvmPackages.llvm}/bin/llvm-cov";
  LLVM_PROFDATA = "${rustc.llvmPackages.llvm}/bin/llvm-profdata";

  shellHook = ''
    ${lib.optionalString (preCommit != null) preCommit.shellHook}
    echo "Anubis MUST Paint the Wall: run 'make' to see what you can do."
  '';
}
