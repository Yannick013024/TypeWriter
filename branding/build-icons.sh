#!/usr/bin/env bash
# Makes every icon file from logo.svg, with the Typst CLI. Needs macOS for the
# .icns file.
set -euo pipefail

cd "$(dirname "$0")"
app_id=io.github.Yannick013024.TypeWriter

# Usage: render PIXELS OUTPUT [MARGIN]
render() {
  mkdir -p "$(dirname "$2")"
  typst compile --ppi 72 --input "size=$1" --input "margin=${3:-0%}" icon.typ "$2"
}

for size in 16 24 32 48 64 128 256 512; do
  render "$size" "hicolor/${size}x$size/apps/$app_id.png"
done
mkdir -p hicolor/scalable/apps
cp logo.svg "hicolor/scalable/apps/$app_id.svg"

# macOS icons have a margin of 100 pixels in 1024
iconset="$(mktemp -d)/TypeWriter.iconset"
trap 'rm -rf "$(dirname "$iconset")"' EXIT
for size in 16 32 128 256 512; do
  render "$size" "$iconset/icon_${size}x$size.png" 9.765625%
  render $((size * 2)) "$iconset/icon_${size}x$size@2x.png" 9.765625%
done
iconutil --convert icns --output TypeWriter.icns "$iconset"

app_icons=../app/macos/Runner/Assets.xcassets/AppIcon.appiconset
for size in 16 32 128 256 512; do
  cp "$iconset/icon_${size}x$size.png" "$app_icons/app_icon_$size.png"
done
cp "$iconset/icon_32x32@2x.png" "$app_icons/app_icon_64.png"
cp "$iconset/icon_512x512@2x.png" "$app_icons/app_icon_1024.png"
