# Maps in game code: other maps, changed tiles, the camera, types
<!-- dangle: depends=567,940 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, plans 570 and 572 (perhaps in `done/`).

## Goal

What 570 and 572 left out because the first game did not need it.

Files: `crates/strobe-game/src/maps.rs`, `src/host.rs`, `js/strobe.js`, `tests/maps.rs`; `crates/strobe-map/src/lib.rs` or `format.rs` (one setter); `crates/strobe-code/src/types.rs`, `types/strobe.d.ts`; the template's `maps` skill.

## Other maps

- `map("cave")` reads `levels/cave.map.json` without showing it. Each call gives a new one that shares nothing. Its `objects` are plain data: `{ id, clip, at, set, data }`. `mark` on it is an error: "Show the map first."
- `this.scene.ground.show("cave")` shows another map in its place; also `show(m)` for one from `map(…)`. Its objects are made anew, and marks are gone.

## Changing and looking

- `m.change(col, row, "grass", layer?)`: changes the shown map for this game: a wall that falls. Not saved, no undo. One setter in `strobe-map` outside the feature `edit`, with the rule for wide tiles; the rest of `edit` stays out of games
- `m.look(col, row, { zoom, time })` moves the view; `m.follow(hero, { edge: 0.3 })` keeps the hero in the middle part, and never shows outside the map unless it is smaller than its box.
- `hero.move(dx, dy)` on a map counts in tiles and stops at tiles that cannot be walked, by a box of `covers`; with sliding along (the way of 540, with cells as walls). `m.free(col, row)`: can be walked and no clip that has `data.blocks` stands there.

## Types

In the types a map is a `MapInstance`. The names of columns are typed from the tile set, tile names as a union, layers too. In `project.d.ts` the names of a map's objects are the map's, only when the scene names one map.

## Tests

- `change` on a wide tile; the file is untouched; `path` goes through the fallen wall.
- `show`: objects anew, marks gone. `follow` near each edge, and on a map smaller than its box.
- `move`: 10,000 random steps in a room of walls, never in one.
- Types: `m.is("wlak", 1, 1)` is an error.
- A game without maps: how much did `strobe.wasm` and `strobe-text.wasm` grow? Write it down. More than 20 KB: find out why. Over a limit in `size.json`: stop and say by how much.

## Left out

Changing maps with undo or saving them from a game; more maps in one scene that share a hero.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-game --features strobe-game/quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
