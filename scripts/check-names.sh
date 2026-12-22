#!/usr/bin/env bash
# Fails if the contents or the name of a tracked file outside spec/ contains a
# name from spec/forbidden-names.txt (R-003).
# Usage: check-names.sh [REPOSITORY]
set -euo pipefail

cd "${1:-$(dirname "$0")/..}"

names=spec/forbidden-names.txt
found=0

if [[ ! -s $names ]]; then
  echo "$names is missing or empty." >&2
  exit 2
fi

if git grep --ignore-case --line-number --fixed-strings -f "$names" -- ':!spec'; then
  found=1
fi
if git ls-files -- ':!spec' | grep --ignore-case --fixed-strings -f "$names"; then
  found=1
fi

if [[ $found -eq 1 ]]; then
  echo "Forbidden names found in the files above." >&2
  exit 1
fi
