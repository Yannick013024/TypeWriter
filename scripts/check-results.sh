#!/usr/bin/env bash
# Decides whether a pull request passes, from the results of the jobs in ci.yml.
# Usage: check-results.sh JSON, the `needs` context of GitHub Actions
set -euo pipefail

results="$1"
jq --raw-output 'to_entries[] | "\(.key): \(.value.result)"' <<<"$results"
jq --exit-status 'length > 0 and all(.[]; .result == "success")' <<<"$results" >/dev/null
