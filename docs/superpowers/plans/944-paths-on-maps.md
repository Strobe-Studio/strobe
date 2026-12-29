# Paths: format, geometry, game code and checks
<!-- dangle: depends=943 -->

Carries out paths and free shapes in `docs/design/maps.md` and `docs/design/game-code.md`, engine side.

This is part 1 of the old plan 944. The Path tool and drawing are 947. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `crates/strobe-game/src/maps.rs`, `crates/strobe-game/js/strobe.js`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

Note: `crates/strobe-map/src/path.rs` already holds pathfinding (the cheapest way). Do not overwrite it. Put the new shape geometry in a new `crates/strobe-game/src/path.rs` (or a new module with another name if the game crate already has one); keep the public functions below.

## Goal

A guard's round, a river's bank and shapes that are not whole cells exist in the map file, can be queried by game code and are checked.

## Files

- `crates/strobe-map/src/format.rs`
- new `crates/strobe-game/src/path.rs`
- `crates/strobe-core/src/maps.rs`, `check.rs`
- `crates/strobe-game/src/maps.rs`, `js/strobe.js`
- tests in `crates/strobe-map`, `crates/strobe-core`, `crates/strobe-game`

## The format

```yaml
objects:
  round-1: {kind: path, points: [[2, 3], [6, 3], [6, 7]], closed: true}
  pond: {kind: water, points: [[1.5, 1], [3, 1.2], [2.5, 3]], closed: true, filled: true}
```

- `points` in place of `at`: columns and rows, with fractions, 2 to 1,000 of them. Having both is an error. `closed` joins the last to the first; `filled` (only with `closed`) says that its inside counts too.
- Kinds (942) may say `closed` and `filled`, so a path tool already knows what it draws.

## Geometry and game code

`path.rs`, without a window:

- `length`
- `at(distance) -> [f32; 2]`
- `inside(point)`
- `cells(map) -> Vec<[i32; 2]>` — the cells whose middle is inside, or that the line crosses

`m.path("round-1")` gives `{ points, closed, length, at(d), inside(col, row), cells() }`; `m.at(col, row)` (from 940) also finds filled ones.

`await hero.follow(m.path("round-1"), { speed: 3, round: true })` walks it straight from point to point, by the moves of 522. It does not look for ways round things; that is `walk` (572).

## Checks

`strobe check` says:

- points outside the map;
- a filled path that crosses itself (a note);
- a `path` whose straight line crosses a cell with `walk` no, with the cell (a note, only when its kind has `walked: yes`).

## Tests

1. Round trips; both `at` and `points`; one point; 1,001 points.
2. `at` at 0, at the end, beyond it (closed: goes on; open: stays); `inside` for points on a corner and an edge; `cells` against a slow method on 200 random shapes.
3. A play script: a guard goes twice round and is where the sum says.
4. Checks: each finding above.

## Left out

The Path tool, drawing and window (947), curves, ways round things, physics with these shapes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-core` and `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
