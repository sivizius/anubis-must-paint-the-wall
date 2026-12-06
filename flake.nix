{
  description = "Anubis MUST Paint the Wall: a tiny browser game";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      git-hooks,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      systemOf = pkgs: pkgs.stdenv.hostPlatform.system;

      preCommitFor =
        pkgs:
        git-hooks.lib.${systemOf pkgs}.run {
          src = ./.;
          hooks = import ./nix/git-hooks.nix {
            inherit (pkgs) lib;
            inherit pkgs;
          };
        };
    in
    {
      packages = forAllSystems (pkgs: {
        default = pkgs.callPackage ./nix/package.nix { };
        # The Rust/WebAssembly version, a preview until it replaces the JavaScript one.
        wasm = pkgs.callPackage ./nix/wasm.nix { };
      });

      # `nix run` serves the game on http://localhost:8000 (or $PORT).
      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = nixpkgs.lib.getExe self.packages.${systemOf pkgs}.default;
          meta.description = "Serve Anubis MUST Paint the Wall locally";
        };
      });

      # The development shell also installs the pre-commit hooks.
      devShells = forAllSystems (pkgs: {
        default = pkgs.callPackage ./nix/shell.nix { preCommit = preCommitFor pkgs; };
      });

      checks = forAllSystems (pkgs: {
        # Building the packages runs the test suites (and, for wasm, fmt and clippy).
        default = self.packages.${systemOf pkgs}.default;
        wasm = self.packages.${systemOf pkgs}.wasm;
        # All pre-commit hooks, run on the whole repository.
        pre-commit = preCommitFor pkgs;
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
