#!/usr/bin/env bash
# Decides whether a pull request passes, from the results of the jobs in ci.yml.
# Every job must have passed. The only exception is `macos` when GitHub had no
# machine for it: then it never started, and the programmer tests on a Mac.
# Usage: check-results.sh JSON, the `needs` context of GitHub Actions
set -euo pipefail

results="$1"
jq --raw-output 'to_entries[] | "\(.key): \(.value.result)"' <<<"$results"

# GitHub doesn't document "abandoned". It gives this result after 15 minutes
# without a machine; a failed test gives "failure"
if jq --exit-status '.macos.result == "abandoned"' <<<"$results" >/dev/null; then
  echo "::warning title=macOS was not tested::GitHub had no macOS machine. Run 'just test' and 'just e2e' on a Mac before merging."
  results="$(jq 'del(.macos)' <<<"$results")"
fi

jq --exit-status 'length > 0 and all(.[]; .result == "success")' <<<"$results" >/dev/null
