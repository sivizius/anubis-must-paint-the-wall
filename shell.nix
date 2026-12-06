# Classic (non-flake) entry point: `nix-shell` opens the development shell.
{
  pkgs ? import ./nix/pinned-nixpkgs.nix { },
}:

pkgs.callPackage ./nix/shell.nix { }
