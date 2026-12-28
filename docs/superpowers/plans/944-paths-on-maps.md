# Paths and free shapes on a map
<!-- dangle: depends=591,942 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `crates/strobe-game/src/maps.rs`, `src/map.tsx`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A guard's round, a river's bank, a part of the map that is not made of whole cells: drawn on the map, and used by game code.

Files: `crates/strobe-map/src/format.rs`, new `src/path.rs`; `crates/strobe-core/src/maps.rs`, `check.rs`; `ext/strobe-native/src/map.rs`; `src/map.tsx`; `crates/strobe-game/src/maps.rs`, `js/strobe.js`; the template's `maps` skill.

## The format

```yaml
objects:
  round-1: {kind: path, points: [[2, 3], [6, 3], [6, 7]], closed: true}
  pond: {kind: water, points: [[1.5, 1], [3, 1.2], [2.5, 3]], closed: true, filled: true}
```

- `points` in place of `at`: columns and rows, with fractions, 2 to 1,000 of them. Having both is an error. `closed` joins the last to the first; `filled` (only with `closed`) says that its inside counts too.
- Kinds (942) may say `closed` and `filled`, so a path tool already knows what it draws.

## In the window

- Tool **Path** (P): each press adds a point, in the middle of a cell; Alt: anywhere. Enter or a press on the first point ends it, Backspace takes the last one back, Escape gives it up.
- A chosen path shows its points. Drag one to move it, press the line to add one, Delete removes a point, and with two points left the whole path.
- Drawn as a line on the ground, over hills, in the kind's colour, with small arrows for its direction; filled ones at 15%.

## For game code

`path.rs`, without a window: `length`, `at(distance) -> [f32; 2]`, `inside(point)`, `cells(map) -> Vec<[i32; 2]>` (the cells whose middle is inside, or that the line crosses). `m.path("round-1")` gives `{ points, closed, length, at(d), inside(col, row), cells() }`; `m.at(col, row)` (940) also finds filled ones.

`await hero.follow(m.path("round-1"), { speed: 3, round: true })` walks it straight from point to point, by the moves of 522. It does not look for ways round things; that is `walk` (572).

## Checks

`strobe check`: points outside the map; a filled path that crosses itself (a note); a `path` whose straight line crosses a cell with `walk` no, with the cell (a note, only when its kind has `walked: yes`).

## Tests

1. Round trips; both `at` and `points`; one point; 1,001 points.
2. `at` at 0, at the end, beyond it (closed: goes on; open: stays); `inside` for points on a corner and an edge; `cells` against a slow method on 200 random shapes.
3. A play script: a guard goes twice round and is where the sum says.
4. The window: draw, move a point, add one, undo each; a line over a hill in the isometric view follows the ground. Look at the picture.

## Left out

Curves, ways round things, physics with these shapes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-game --features strobe-game/quick`.
- Every test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
