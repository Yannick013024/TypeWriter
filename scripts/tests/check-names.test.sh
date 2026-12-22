#!/usr/bin/env bash
# Tests for scripts/check-names.sh (R-003).
# Each test runs the script on a temporary git repository with made-up names.
set -uo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/check-names.sh"
failures=0

# Creates a repository whose only forbidden name is "Acmeville".
new_repo() {
  repo="$(mktemp -d)"
  git -C "$repo" init --quiet
  mkdir "$repo/spec"
  echo "Acmeville" >"$repo/spec/forbidden-names.txt"
  echo "Nothing special here" >"$repo/README.md"
}

# Usage: expect DESCRIPTION EXIT_STATUS [TEXT_IN_OUTPUT]
expect() {
  git -C "$repo" add --all 2>/dev/null # fails when a test damages the index
  local output status
  output="$(bash "$script" "$repo" 2>&1)"
  status=$?
  if [[ $status -eq $2 && $output == *"${3:-}"* ]]; then
    echo "PASS $1"
  else
    echo "FAIL $1: expected status $2 and output with '${3:-}', got status $status: $output"
    failures=$((failures + 1))
  fi
  rm -rf "$repo"
}

new_repo
echo "Made for Acmeville" >"$repo/notes.md"
expect "finds a name in file contents" 1 "notes.md"

new_repo
echo "made for ACMEVILLE" >"$repo/notes.md"
expect "ignores case" 1 "notes.md"

new_repo
echo "Nothing" >"$repo/acmeville-logo.txt"
expect "finds a name in a file name" 1 "acmeville-logo.txt"

new_repo
rm "$repo/spec/forbidden-names.txt"
expect "fails when the list of names is missing" 2 "forbidden-names.txt"

new_repo
: >"$repo/spec/forbidden-names.txt"
expect "fails when the list of names is empty" 2 "forbidden-names.txt"

new_repo
echo "Acmeville" >"$repo/spec/mission.md"
expect "ignores the spec folder" 0

new_repo
expect "passes on a clean repository" 0

new_repo
echo "Acmeville" >"$repo/notes.md"
git -C "$repo" add --all
echo "damaged" >"$repo/.git/index"
expect "fails when git fails" 2 "git"

new_repo
git -C "$repo" add --all
chmod 000 "$repo/spec/forbidden-names.txt"
expect "fails when the list of names can't be read" 2 "could not search"

exit $((failures > 0))
