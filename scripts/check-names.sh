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

# Also stops when git itself fails, so that a problem never looks like a pass
if ! files="$(git ls-files -- ':!spec')"; then
  echo "git could not list the files." >&2
  exit 2
fi

if grep --ignore-case --fixed-strings -f "$names" <<<"$files"; then
  found=1
fi

status=0
git grep --ignore-case --line-number --fixed-strings -f "$names" -- ':!spec' || status=$?
case $status in
  0) found=1 ;;
  1) ;; # nothing found
  *)
    echo "git could not search the files." >&2
    exit 2
    ;;
esac

if [[ $found -eq 1 ]]; then
  echo "Forbidden names found in the files above." >&2
  exit 1
fi
