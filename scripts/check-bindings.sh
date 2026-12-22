#!/usr/bin/env bash
# Fails if the generated Rust-Dart bindings do not match the Rust API.
set -euo pipefail

cd "$(dirname "$0")/.."

dart=app/lib/src/rust
rust=core/crates/tw-bridge/src/frb_generated.rs

before="$(mktemp -d)"
trap 'rm -rf "$before"' EXIT
cp -R "$dart" "$before/dart"
cp "$rust" "$before/rust.rs"

just gen

if ! diff -r "$before/dart" "$dart" || ! diff "$before/rust.rs" "$rust"; then
  echo "The bindings were out of date. 'just gen' has updated them: commit the result." >&2
  exit 1
fi
