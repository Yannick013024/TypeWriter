#!/usr/bin/env bash
# Tests for scripts/check-results.sh (R-001).
set -uo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/check-results.sh"
failures=0

# Usage: expect DESCRIPTION pass|fail LINUX_RESULT MACOS_RESULT [TEXT_IN_OUTPUT]
expect() {
  local json output outcome=pass
  json="{\"test-linux\": {\"result\": \"$3\", \"outputs\": {}}, \"macos\": {\"result\": \"$4\", \"outputs\": {}}}"
  output="$(bash "$script" "$json" 2>&1)" || outcome=fail
  if [[ $outcome == "$2" && $output == *"${5:-}"* ]]; then
    echo "PASS $1"
  else
    echo "FAIL $1: expected $2 and output with '${5:-}', got $outcome: $output"
    failures=$((failures + 1))
  fi
}

expect "passes when every job passed" pass success success
expect "passes with a warning when GitHub had no machine for macOS" pass success abandoned "::warning"
expect "fails when a test on macOS failed" fail success failure
expect "fails when someone cancelled the job on macOS" fail success cancelled
expect "fails when the job on macOS was skipped" fail success skipped
expect "fails when a test on Linux failed" fail failure success
expect "fails when a test on Linux failed and macOS had no machine" fail failure abandoned
expect "fails when GitHub had no machine for Linux" fail abandoned success

if bash "$script" '{}' >/dev/null 2>&1; then
  echo "FAIL fails without any results: it passed"
  failures=$((failures + 1))
else
  echo "PASS fails without any results"
fi

exit $((failures > 0))
