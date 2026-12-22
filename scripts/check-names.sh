#!/usr/bin/env bash
# Fails if a tracked file contains a name from spec/forbidden-names.txt (R-003).
# Usage: check-names.sh [REPOSITORY]
set -euo pipefail

cd "${1:-$(dirname "$0")/..}"

if git grep --ignore-case --line-number --fixed-strings -f spec/forbidden-names.txt -- ':!spec'; then
  echo "Forbidden names found in the files above." >&2
  exit 1
fi
