{
  lib,
  mkShell,
  stdenv,
  nodejs,
  python3,
  gnumake,
  imagemagick,
  chromium,
}:

mkShell {
  packages = [
    nodejs # tests and tools
    python3 # `make serve`
    gnumake
    imagemagick # `make gif`
  ]
  # Chromium (for `make gif`) is not packaged for every platform.
  ++ lib.optional (lib.meta.availableOn stdenv.hostPlatform chromium) chromium;

  shellHook = ''
    echo "Anubis MUST Paint the Wall: run 'make' to see what you can do."
  '';
}
