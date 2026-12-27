#!/usr/bin/env bash
# Tests the engine, then the real window on a throwaway copy of the example.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test -q
# The code of games runs in an engine that only this feature brings.
cargo test -q -p strobe-game --features quick
mkdir -p .nsh/shots
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r examples/first-bounce "$work/project"
STROBE_MUTE=1 STROBE_PROJECT="$work/project" scripts/hidden.sh nsh test --target linux "$@"
# The window saved what it drew: two drawings with a smooth in-between.
grep -q '"at": 21' "$work/project/scenes/test-ride.scene.json"
grep -q '"tween": "smooth"' "$work/project/scenes/test-ride.scene.json"
grep -q '# Written in the test' "$work/project/docs/game-design.md"
echo "Saved scene and document are right."
