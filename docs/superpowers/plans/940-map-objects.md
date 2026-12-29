# Map objects: format, areas, links and checks
<!-- dangle: depends=933 -->

Carries out "objects with their settings" of `docs/design/maps.md`, engine side.

This is part 1 of the old plan 940. The Object tool and Properties are 941. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/library.md` (settings), `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `crates/strobe-core/src/check.rs`, `crates/strobe-game/src/maps.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**What is there already:** places without a clip, `kind`, `covers` and links are in the format since 910; stand-ins from `levels/kinds.yaml` since 922. Keep them working.

## Goal

Put objects with settings, areas, links and game access into the map format and checks.

## Files

- `crates/strobe-map/src/format.rs` — areas and links
- `crates/strobe-core/src/check.rs` — findings
- `crates/strobe-game/src/maps.rs` and `js/strobe.js` — access from game code
- map/core/game tests where map format and game map tests live (e.g. `crates/strobe-map/tests`, `crates/strobe-core/tests/maps.rs`, `crates/strobe-game/tests/maps.rs`)

## The format

```yaml
objects:
  gate-1: {name: gate, clip: library/Gate.clip.yaml, at: [6, 1], set: {color: "#8b5a2b"}}
  lever-1: {clip: library/Lever.clip.yaml, at: [2, 4], data: {opens: "@gate-1", delay: 0.5}}
  area-1: {name: trap, at: [3, 3], covers: [2, 1], data: {damage: 10}}
```

- An object without `clip` is an **area**: `covers` is its columns and rows, its `at` the middle of its first cell. Nothing is drawn in the game.
- A text in `data` that begins with `@` and an id is a **link** to another object. Text that should begin with `@` is written `@@`.
- `covers` on an object with a clip says how much ground it takes, for what is in front (plan 920 used the clip's `data.covers` or 0.6; this one wins).
- Two objects may have the same `name`; ids are unique.
- Keep `data` in its written order.

## Checks

`strobe check` says:

- a link to an object that is not there;
- an unknown setting, or one of the wrong type (link checking against plain data; typed kinds are 942–943);
- a clip that is missing;
- an object outside the map;
- an object whose cell has `walk` no, as a note.

Removing an object that others link to asks nothing: the links stay, and Properties (941) shows them in red with "gate-1 is gone". Undo brings it back.

## For game code

Make sure the map API used by game code has: `map.object(id)`, `map.named(name)` and `map.of_kind(kind)` (all of them), `map.at(col, row)` (objects and areas over a cell), and that `data` keeps its order. Follow how 570 exposes map methods; update both Rust and `js/strobe.js` if that is where the methods live.

## Tests

- Round trips of the three lines above; `@@` escapes a literal `@`; a link to nothing is a check finding, not a failure to load.
- Moving, doubling (new id, same settings; links between two doubled objects go to the doubles), removing — format-level checks here if not already in 941.
- `strobe check` reports each finding above with the right object/cell.
- In a game test, `map.object(id)`, `map.named(name)`, `map.of_kind(kind)`, `map.at(col, row)` find the right objects and areas, and `data` order is kept.

## Left out

The Object tool, Properties, links drawn, Objects list (941), typed settings and kinds (942–945), paths (944–947), objects drawn by code.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-core -p strobe-game`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
