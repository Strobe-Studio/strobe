#!/usr/bin/env bash
# A trial, taken out by plan 550: starts the built program, sees that a second script engine answers in it,
# closes its window and sees that it ends with exit code 0. Needs sway. Build the program first:
#   nsh package --target linux
#   scripts/try-engine.sh .nsh/out/<folder>/<program>
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -z "${STROBE_HIDDEN:-}" ]; then
  unset STROBE_SHOW
  exec scripts/hidden.sh "$0" "$@"
fi
work=$(mktemp -d)
trap 'kill "${app:-}" 2>/dev/null || true; rm -rf "$work"' EXIT
cp -r examples/first-bounce "$work/project"
XDG_DATA_HOME="$work/data" XDG_CONFIG_HOME="$work/config" XDG_CACHE_HOME="$work/cache" \
  STROBE_MUTE=1 STROBE_PROJECT="$work/project" STROBE_TRY_ENGINE=1 "$1" >"$work/log" 2>&1 &
app=$!
fail() { echo "$1" >&2; cat "$work/log" >&2; exit 1; }
for _ in $(seq 200); do grep -q "second engine says" "$work/log" && break; kill -0 $app 2>/dev/null || break; sleep 0.1; done
grep "A second engine says 2, and 200 rounds went well." "$work/log" || fail "The second engine did not answer."
# hidden.sh started both this script and the hidden sway.
socket="$XDG_RUNTIME_DIR/sway-ipc.$(id -u).$(pgrep -P $PPID -x sway).sock"
# The engine may answer before the window is there.
closed=
for _ in $(seq 100); do
  swaymsg -s "$socket" '[app_id=".*"] kill' >"$work/sway" 2>&1 && closed=1 && break
  sleep 0.1
done
[ -n "$closed" ] || { cat "$work/sway" >&2; fail "The window could not be closed."; }
for _ in $(seq 100); do kill -0 $app 2>/dev/null || break; sleep 0.1; done
kill -0 $app 2>/dev/null && fail "The program did not end."
code=0; wait $app || code=$?
[ $code = 0 ] || fail "The program ended with exit code $code."
echo "Closing the window ended the program with exit code 0."
