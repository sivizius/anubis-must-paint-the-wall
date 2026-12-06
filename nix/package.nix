{
  lib,
  stdenvNoCC,
  nodejs,
  python3,
  runtimeShell,
}:

stdenvNoCC.mkDerivation (finalAttrs: {
  pname = "anubis-must-paint-the-wall";
  version = "1.0.0";

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../index.html
      ../game.js
      ../style.css
      ../manifest.webmanifest
      ../sw.js
      ../icons
      ../test
      # for the release tests
      ../package.json
      ./package.nix
      ../CHANGELOG.md
      ../tools/release-notes.sh
    ];
  };

  nativeCheckInputs = [ nodejs ];
  doCheck = true;

  checkPhase = ''
    runHook preCheck
    node --check game.js
    node --test test/*.test.mjs
    runHook postCheck
  '';

  # The site itself, plus a small launcher that serves it locally.
  installPhase = ''
    runHook preInstall

    site=$out/share/${finalAttrs.pname}
    mkdir -p $site $out/bin
    cp -r index.html game.js style.css manifest.webmanifest sw.js icons $site/

    cat > $out/bin/${finalAttrs.pname} <<'EOF'
    #!${runtimeShell}
    port="''${PORT:-8000}"
    echo "Anubis is waiting at http://localhost:$port/"
    exec ${lib.getExe python3} -m http.server "$port" --bind 127.0.0.1 --directory "@site@"
    EOF
    substituteInPlace $out/bin/${finalAttrs.pname} --replace-fail "@site@" "$site"
    chmod +x $out/bin/${finalAttrs.pname}

    runHook postInstall
  '';

  meta = {
    description = "Browser game: Anubis must paint the wall before the cat knocks over the bucket";
    homepage = "https://github.com/sivizius/anubis-must-paint-the-wall";
    license = lib.licenses.eupl12;
    platforms = lib.platforms.all;
    mainProgram = finalAttrs.pname;
  };
})
