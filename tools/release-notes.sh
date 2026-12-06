#!/usr/bin/env bash
# Prints the CHANGELOG.md section of a version, for the release notes.
#   tools/release-notes.sh 1.0.0
set -euo pipefail
version=${1:?usage: release-notes.sh VERSION}
notes=$(awk -v heading="## [${version}]" '
  index($0, heading) == 1 { found = 1; next }
  found && /^## \[/ { exit }
  found && /^\[.*\]: / { exit }
  found { print }
' "$(dirname "$0")/../CHANGELOG.md")
if [ -z "${notes//[[:space:]]/}" ]; then
  echo "CHANGELOG.md has no section for ${version}" >&2
  exit 1
fi
# GitHub shows every line break in release notes, so join the lines that
# CHANGELOG.md wraps: list item continuations and paragraph lines.
printf '%s\n' "$notes" | awk '
  function flush() { if (line != "") print line; line = "" }
  /^$/ { flush(); print ""; next }
  /^(#|- |\[)/ { flush(); line = $0; next }
  { sub(/^ +/, ""); line = (line == "") ? $0 : line " " $0 }
  END { flush() }
' | sed '/./,$!d' # no leading empty lines

# From 2.0.0 on, every release has the desktop app too: say which file is which.
# One line per item, as GitHub shows every line break.
if [ "${version%%.*}" -ge 2 ]; then
  name="anubis-must-paint-the-wall-v${version}"
  cat <<NOTES

### Downloads

- **Browser:** play at <https://sivizius.github.io/anubis-must-paint-the-wall/>, or host \`${name}.zip\` yourself.
- **Linux** (glibc 2.35 or newer, X11 or Wayland): \`${name}-x86_64-unknown-linux-gnu.tar.gz\` or \`${name}-aarch64-unknown-linux-gnu.tar.gz\`; with Nix: \`nix run github:sivizius/anubis-must-paint-the-wall/v${version}#desktop\`.
- **Windows** (10 or later, x86_64): \`${name}-x86_64-pc-windows-msvc.zip\`. Not signed: if SmartScreen warns, choose *More info → Run anyway*.
- **macOS** (11 or later, Apple silicon and Intel): \`${name}-universal-apple-darwin.zip\`. Not notarised: right-click the app and choose *Open* the first time.

\`SHA256SUMS\` has the checksums of all files. [INSTALL.md](https://github.com/sivizius/anubis-must-paint-the-wall/blob/v${version}/INSTALL.md#desktop-app) explains how to run the desktop app on each system.
NOTES
fi
