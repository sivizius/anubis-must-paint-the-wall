{
  description = "Anubis MUST Paint the Wall: a tiny browser game";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Builds the Rust dependencies once, as their own cached derivations.
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    {
      self,
      nixpkgs,
      git-hooks,
      crane,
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
      rustFor = pkgs: pkgs.callPackage ./nix/rust.nix { craneLib = crane.mkLib pkgs; };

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
        # The game, compiled from Rust to WebAssembly: a static site with a launcher.
        default = (rustFor pkgs).site;
        wasm = self.packages.${systemOf pkgs}.default;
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

      # Separate derivations, so they run in parallel and are cached one by one.
      checks = forAllSystems (
        pkgs:
        (rustFor pkgs).checks
        // {
          # The site, including the size check of the .wasm.
          site = self.packages.${systemOf pkgs}.default;
          # All pre-commit hooks, run on the whole repository.
          pre-commit = preCommitFor pkgs;
        }
      );

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
