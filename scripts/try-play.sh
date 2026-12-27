#!/usr/bin/env bash
# Plays games in the built program: says how much memory 100 starts and ends of a game with code leave behind, and how much
# of a step's time 1,000 clips with code take ("used"; 0.48 is 8 ms). Then it closes the window while the game runs and sees that the program ends with exit code 0. Needs sway. Build the program first:
#   nsh package --target linux --name "Try play" --id dev.strobe.tryplay --app-version 0.1.0 -o .nsh/out/try-play src/try-play.tsx
#   scripts/try-play.sh .nsh/out/try-play/<folder>/<program>
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -z "${STROBE_HIDDEN:-}" ]; then
  unset STROBE_SHOW
  exec scripts/hidden.sh "$0" "$@"
fi
work=$(mktemp -d)
trap 'kill "${app:-}" 2>/dev/null || true; rm -rf "$work"' EXIT
# The name of the folder tells src/try-play.tsx to play its scene of 1,000 clips.
cp -r examples/first-bounce "$work/play-many"
XDG_DATA_HOME="$work/data" XDG_CONFIG_HOME="$work/config" XDG_CACHE_HOME="$work/cache" \
  STROBE_MUTE=1 STROBE_PROJECT="$work/play-many" "$1" >"$work/log" 2>&1 &
app=$!
fail() { echo "$1" >&2; cat "$work/log" >&2; exit 1; }
memory() {
  for _ in $(seq 300); do grep -q "Rounds: $1\$" "$work/log" && break; kill -0 $app 2>/dev/null || break; sleep 0.1; done
  grep -q "Rounds: $1\$" "$work/log" || fail "The game did not start and end $1 times."
  sleep 1
  echo "After $1 games: $(awk '/VmRSS/ { print int($2 / 1024) }' /proc/$app/status) MB"
}
memory 20
memory 120
for _ in $(seq 200); do [ "$(grep -c "The game: " "$work/log")" -ge 10 ] && break; kill -0 $app 2>/dev/null || break; sleep 0.1; done
last=$(grep "The game: " "$work/log" | tail -1)
echo "$last"
[[ "$last" == *'"on":true'* ]] || fail "The game does not run."
# hidden.sh started both this script and the hidden sway.
socket="$XDG_RUNTIME_DIR/sway-ipc.$(id -u).$(pgrep -P $PPID -x sway).sock"
swaymsg -s "$socket" '[app_id=".*"] kill' >"$work/sway" 2>&1 || { cat "$work/sway" >&2; fail "The window could not be closed."; }
for _ in $(seq 100); do kill -0 $app 2>/dev/null || break; sleep 0.1; done
kill -0 $app 2>/dev/null && fail "The program did not end."
code=0; wait $app || code=$?
[ $code = 0 ] || fail "The program ended with exit code $code."
echo "Closing the window while the game ran ended the program with exit code 0."
