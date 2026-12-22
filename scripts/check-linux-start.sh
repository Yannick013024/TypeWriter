#!/usr/bin/env bash
# Starts the app on a virtual Linux screen and takes a screenshot (P1.1).
# Usage: check-linux-start.sh x11|wayland SCREENSHOT
#
# Needs xvfb, x11-utils, imagemagick and, for Wayland, weston. Weston itself runs inside
# the virtual X11 screen, so that the screenshot works the same way.
set -euo pipefail

display_server="$1"
screenshot="$(realpath "$2")"
cd "$(dirname "$0")/../app"

if [[ -z ${INSIDE_XVFB:-} ]]; then
  INSIDE_XVFB=1 exec xvfb-run --auto-servernum --server-args="-screen 0 1280x800x24" \
    "../scripts/$(basename "$0")" "$display_server" "$screenshot"
fi

XDG_DATA_HOME="$(mktemp -d)"
XDG_RUNTIME_DIR="$(mktemp -d)"
export XDG_DATA_HOME XDG_RUNTIME_DIR
export GDK_BACKEND="$display_server" LIBGL_ALWAYS_SOFTWARE=1
chmod 700 "$XDG_RUNTIME_DIR"
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

# Usage: wait_for SECONDS PATH
wait_for() {
  for _ in $(seq "$1"); do
    [[ -e $2 ]] && return
    sleep 1
  done
  echo "$2 did not appear within $1 seconds" >&2
  return 1
}

if [[ $display_server == wayland ]]; then
  weston --backend=x11 --width=1200 --height=720 --socket=wayland-test --idle-time=0 &
  wait_for 20 "$XDG_RUNTIME_DIR/wayland-test"
  export WAYLAND_DISPLAY=wayland-test
  # The app must not be able to fall back to X11
  app_env=(env --unset=DISPLAY)
else
  app_env=(env --unset=WAYLAND_DISPLAY)
fi

"${app_env[@]}" fvm flutter test integration_test -d linux

fvm flutter build linux --debug
"${app_env[@]}" build/linux/x64/debug/bundle/typewriter &
app=$!
wait_for 30 "$XDG_DATA_HOME/io.github.Yannick013024.TypeWriter/settings.toml"
sleep 5 # Give the window time to draw
import -window root "$screenshot"
kill -0 "$app" # The app is still running

# On Wayland the icon comes from the installed desktop file instead (P3.8)
if [[ $display_server == x11 ]]; then
  # xprop reads 500,000 bytes by default; an icon of this size has 524,304
  icon="$(xprop -len 600000 -name TypeWriter -notype _NET_WM_ICON)"
  if [[ $icon != *"Icon (256 x 256)"* ]]; then
    echo "The window has no icon: ${icon:0:200}" >&2
    exit 1
  fi
fi
