# The nixpkgs revision from flake.lock, so that `nix-build` and `nix-shell`
# use exactly the same packages as the flake.
let
  lock = builtins.fromJSON (builtins.readFile ../flake.lock);
  nixpkgs = lock.nodes.nixpkgs.locked;
in
import (fetchTarball {
  url = "https://github.com/${nixpkgs.owner}/${nixpkgs.repo}/archive/${nixpkgs.rev}.tar.gz";
  sha256 = nixpkgs.narHash;
})
