# crane at the revision from flake.lock, for the classic (non-flake) entry
# points, so they build exactly like the flake.
{ pkgs }:
let
  lock = builtins.fromJSON (builtins.readFile ../flake.lock);
  crane = lock.nodes.crane.locked;
in
import (fetchTarball {
  url = "https://github.com/${crane.owner}/${crane.repo}/archive/${crane.rev}.tar.gz";
  sha256 = crane.narHash;
}) { inherit pkgs; }
