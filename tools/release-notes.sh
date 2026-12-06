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
printf '%s\n' "$notes"
