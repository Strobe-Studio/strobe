#!/usr/bin/env bash
# Runs a command on a screen nobody sees, so its windows do not get in the way:
#   scripts/hidden.sh nsh test --target linux App.test.tsx
# For Play.test.tsx it holds the key 1 for a while when there is a file hold-a-key.txt in STROBE_PROJECT. That needs wtype.
# Uses sway without a monitor. Without sway, or outside Linux, it runs the command as it is.
set -euo pipefail
if [ "$(uname)" != Linux ] || [ -n "${STROBE_SHOW:-}" ] || [ -n "${STROBE_HIDDEN:-}" ]; then exec "$@"; fi
if ! command -v sway >/dev/null; then
  echo "sway is not installed, so windows will show." >&2
  exec "$@"
fi
dir=$(mktemp -d)
cat >"$dir/config" <<'END'
xwayland disable
output HEADLESS-1 resolution 2560x1600 position 0 0
default_border none
default_floating_border none
for_window [app_id=".*"] floating enable
exec sh -c 'echo "$WAYLAND_DISPLAY" > "$STROBE_SCREEN.new" && mv "$STROBE_SCREEN.new" "$STROBE_SCREEN"'
END
env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK -u I3SOCK STROBE_SCREEN="$dir/screen" \
  WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 sway -c "$dir/config" >"$dir/log" 2>&1 &
sway=$!
trap 'kill $sway ${keys:-} 2>/dev/null || true; wait $sway 2>/dev/null || true; rm -rf "$dir"' EXIT
trap 'exit 130' INT TERM
for _ in $(seq 100); do [ -s "$dir/screen" ] && break; kill -0 $sway 2>/dev/null || break; sleep 0.1; done
if [ ! -s "$dir/screen" ]; then
  echo "The hidden screen did not start:" >&2
  tail -5 "$dir/log" >&2
  exit 1
fi
# wtype numbers its keys in the order it names them: Escape, which is only let go, takes the place of Escape, and 1 its own.
hold() {
  while sleep 0.2; do
    [ -f "$STROBE_PROJECT/hold-a-key.txt" ] || continue
    rm -f "$STROBE_PROJECT/hold-a-key.txt"
    WAYLAND_DISPLAY="$(cat "$dir/screen")" wtype -s 500 -p Escape -P 1 -s 800 -p 1 -s 200 || true
  done
}
if [ -n "${STROBE_PROJECT:-}" ] && command -v wtype >/dev/null; then hold & keys=$!; fi
env -u DISPLAY WAYLAND_DISPLAY="$(cat "$dir/screen")" GDK_BACKEND=wayland STROBE_HIDDEN=1 "$@"
