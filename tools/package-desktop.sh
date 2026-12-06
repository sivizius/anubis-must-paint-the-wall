#!/usr/bin/env bash
# Packs the desktop app of one target into its release archive, in the current
# directory (or OUT_DIR), and prints the archive's name.
#   tools/package-desktop.sh VERSION TARGET BINARY
#
#   VERSION  the version without the v, e.g. 2.0.0
#   TARGET   x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu, x86_64-pc-windows-msvc
#            or universal-apple-darwin (the archive's name ends in it)
#   BINARY   the built program (`cargo build --profile desktop -p game-desktop`);
#            for macOS a universal binary (lipo)
#
# The archive holds one directory, anubis-must-paint-the-wall-vVERSION-TARGET,
# with the program (on macOS an app bundle), LICENSE, CREDITS.md, OFL.txt (the
# licence of the built-in font), THIRD-PARTY-LICENCES.txt (the Rust crates in the
# program and their licences, from `make third-party-licences`; THIRD_PARTY_LICENCES
# for another path) and a README.txt:
#   Linux    .tar.gz  also the .desktop file and the icon
#   Windows  .zip     anubis-must-paint-the-wall.exe
#   macOS    .zip     Anubis MUST Paint the Wall.app, ad-hoc signed, with its .icns
#                     (made with sips and iconutil, so packed on macOS only)
#
# Used by .github/workflows/desktop.yml; run it locally to check the Linux layout:
#   cargo build --profile desktop -p game-desktop
#   make third-party-licences
#   tools/package-desktop.sh 2.0.0 x86_64-unknown-linux-gnu target/desktop/anubis-must-paint-the-wall
set -euo pipefail

version=${1:?usage: package-desktop.sh VERSION TARGET BINARY}
target=${2:?usage: package-desktop.sh VERSION TARGET BINARY}
binary=${3:?usage: package-desktop.sh VERSION TARGET BINARY}
out_dir=$(realpath "${OUT_DIR:-.}")
root=$(realpath "$(dirname "$0")/..")
binary=$(realpath "$binary")
third_party_licences=${THIRD_PARTY_LICENCES:-$root/target/THIRD-PARTY-LICENCES.txt}
if [ ! -s "$third_party_licences" ]; then
  echo "No $third_party_licences: run \`make third-party-licences\` first." >&2
  exit 1
fi
third_party_licences=$(realpath "$third_party_licences")

program=anubis-must-paint-the-wall
title="Anubis MUST Paint the Wall"
name="${program}-v${version}-${target}"
icons="$root/crates/game-web/www/icons"

staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
directory="$staging/$name"
mkdir -p "$directory"

cp "$root/LICENSE" "$root/CREDITS.md" "$root/crates/game-render-skia/fonts/OFL.txt" "$third_party_licences" \
  "$directory/"

# The README.txt, from the part all platforms share and the part of this one.
readme() {
  cat <<EOF
${title} ${version}
$(printf '%*s' "$((${#title} + ${#version} + 1))" '' | tr ' ' '=')

Anubis must paint the wall before nightfall, and before the cat knocks over
the bucket. This is the native desktop app: no browser needed.
https://github.com/sivizius/anubis-must-paint-the-wall

EOF
  cat
  cat <<EOF

Controls: arrow keys or WASD move and climb, Space paints; or hold the mouse
button where Anubis should go. F or F11 switch to full screen, P or Esc pause,
I shows the credits; gamepads work too. \`--help\` lists every key and option.

The game is free software under the EUPL-1.2 (LICENSE). CREDITS.md lists the
sounds, melodies and the font it contains; the font, Noto Sans, is under the
SIL Open Font License 1.1 (OFL.txt). THIRD-PARTY-LICENCES.txt lists the Rust
crates built into the program, with their licences.
EOF
}

case "$target" in
  *-linux-*)
    install -m755 "$binary" "$directory/$program"
    install -m644 "$root/crates/game-desktop/$program.desktop" "$directory/"
    install -m644 "$icons/icon-512.png" "$directory/$program.png"
    install -m644 "$icons/icon.svg" "$directory/$program.svg"
    readme > "$directory/README.txt" <<EOF
Run
---

    ./${program}            (or --full-screen)

It needs glibc 2.35 or newer (Debian 12, Ubuntu 22.04, Fedora 36, Raspberry
Pi OS bookworm and their successors), ALSA (libasound.so.2) and libudev (libudev.so.1), and loads
the libraries of your session when it starts: on X11 libX11, libXcursor,
libXi, libXrandr and libxkbcommon-x11, on Wayland libwayland-client and
libxkbcommon. Desktop distributions have all of these; on Debian or Ubuntu,
for example: sudo apt install libasound2 libudev1 libx11-6 libxcursor1
libxi6 libxrandr2 libxkbcommon-x11-0 libwayland-client0
(libasound2t64 instead of libasound2 from Debian 13 and Ubuntu 24.04 on).
No sound card is needed: without one, the game stays silent.

Install for your user (optional), so that it appears among your applications:

    install -Dm755 ${program} ~/.local/bin/${program}
    install -Dm644 ${program}.desktop ~/.local/share/applications/${program}.desktop
    install -Dm644 ${program}.png ~/.local/share/icons/hicolor/512x512/apps/${program}.png

(~/.local/bin must be on your PATH.) With Nix, there is also:

    nix run github:sivizius/anubis-must-paint-the-wall/v${version}#desktop
EOF
    archive="$name.tar.gz"
    tar --create --gzip --owner=0 --group=0 --numeric-owner \
      --file "$out_dir/$archive" --directory "$staging" "$name"
    ;;

  *-windows-*)
    cp "$binary" "$directory/$program.exe"
    readme > "$directory/README.txt" <<EOF
Run
---

Double-click ${program}.exe. Windows 10 or later.

The program is not signed, so Windows SmartScreen may warn that it comes from
an unknown publisher: choose "More info", then "Run anyway". The checksums of
the release (SHA256SUMS) show that the download is the one that was built.

From a terminal: ${program}.exe --full-screen, or --help for every option.
Its output only shows when redirected, e.g. ${program}.exe --help | more;
otherwise it appears in a message box.
EOF
    archive="$name.zip"
    # Git for Windows' Bash has no zip, but the runners have 7-Zip.
    if command -v zip > /dev/null; then
      (cd "$staging" && zip -qr -X "$out_dir/$archive" "$name")
    else
      (cd "$staging" && 7z a -tzip -bso0 -bsp0 "$out_dir/$archive" "$name")
    fi
    ;;

  *-apple-darwin)
    app="$directory/$title.app"
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
    install -m755 "$binary" "$app/Contents/MacOS/$program"

    # The icon, in every size macOS asks for, from the 512 × 512 PNG.
    iconset="$staging/$program.iconset"
    mkdir -p "$iconset"
    for size in 16 32 128 256 512; do
      sips -z "$size" "$size" "$icons/icon-512.png" --out "$iconset/icon_${size}x${size}.png" > /dev/null
      double=$((size * 2))
      if [ "$double" -le 512 ]; then
        sips -z "$double" "$double" "$icons/icon-512.png" --out "$iconset/icon_${size}x${size}@2x.png" > /dev/null
      fi
    done
    iconutil --convert icns --output "$app/Contents/Resources/$program.icns" "$iconset"

    cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>${title}</string>
  <key>CFBundleExecutable</key>
  <string>${program}</string>
  <key>CFBundleIconFile</key>
  <string>${program}</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.sivizius.anubis-must-paint-the-wall</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Anubis</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${version}</string>
  <key>CFBundleVersion</key>
  <string>${version}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.arcade-games</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSHumanReadableCopyright</key>
  <string>EUPL-1.2</string>
</dict>
</plist>
EOF
    plutil -lint "$app/Contents/Info.plist" > /dev/null
    # Ad-hoc: no identity, not notarised; Apple silicon runs nothing unsigned.
    codesign --force --deep --sign - "$app"

    readme > "$directory/README.txt" <<EOF
Run
---

Move "${title}.app" to your Applications folder (optional) and open it.
macOS 11 or later, on Apple silicon or Intel.

The app is not notarised by Apple, so the first time macOS says it cannot
check it for malicious software. Either right-click the app (or Control-click),
choose Open, and confirm with Open; on macOS 15 and later, open it once, then
choose "Open Anyway" in System Settings, Privacy & Security. Or remove the
quarantine flag in the Terminal:

    xattr -d com.apple.quarantine "/Applications/${title}.app"

From the Terminal, with options (--full-screen, --help):

    "/Applications/${title}.app/Contents/MacOS/${program}" --help
EOF
    archive="$name.zip"
    # ditto keeps the bundle's symbolic links, permissions and signature.
    ditto -c -k --keepParent "$directory" "$out_dir/$archive"
    ;;

  *)
    echo "Unknown target: $target" >&2
    exit 1
    ;;
esac

echo "$archive"
