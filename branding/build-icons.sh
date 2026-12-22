#!/usr/bin/env bash
# Makes every icon file from logo.svg, with the Typst CLI.
set -euo pipefail

cd "$(dirname "$0")"
app_id=io.github.Yannick013024.TypeWriter

# Usage: render PIXELS OUTPUT
render() {
  mkdir -p "$(dirname "$2")"
  typst compile --ppi 72 --input "size=$1" icon.typ "$2"
}

for size in 16 24 32 48 64 128 256 512; do
  render "$size" "hicolor/${size}x$size/apps/$app_id.png"
done
mkdir -p hicolor/scalable/apps
cp logo.svg "hicolor/scalable/apps/$app_id.svg"
