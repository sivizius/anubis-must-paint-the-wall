# Classic (non-flake) entry point: `nix-build` builds the game.
{
  pkgs ? import ./nix/pinned-nixpkgs.nix { },
}:

(pkgs.callPackage ./nix/rust.nix { craneLib = import ./nix/pinned-crane.nix { inherit pkgs; }; })
.site
