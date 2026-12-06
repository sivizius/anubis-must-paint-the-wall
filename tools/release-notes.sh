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
