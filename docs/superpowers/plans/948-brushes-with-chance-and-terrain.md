# Brushes with chance and terrain: engine
<!-- dangle: depends=952 -->

Carries out brushes with chance and terrain in `docs/design/maps.md`, engine side.

This is part 1 of the old plan 948. The window tile hand, weights and Terrain brush are 953. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `edges.rs` (935), `src/map.tsx`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Put down a forest that does not look like a grid, and mix sand beside snow with the right corner pictures, while the map rows stay plain tile names.

## Files

- `crates/strobe-map/src/edit.rs`, `edges.rs`
- new `crates/strobe-map/src/brush.rs`
- `crates/strobe-core/src/maps.rs`
- new `crates/strobe-map/tests/brush.rs`
- `docs/design/maps.md` only if a wording needs correcting

## A brush with chance

- A brush file is `levels/brushes/<name>.brush.yaml`:

```yaml
strobe: 1
name: Forest
tiles: {tree: 5, bush: 2, stone: 1}
empty: 8
scatter: true
heights: false
```

- `brush.rs` reads and writes this file (through `strobe-core`'s YAML reader/writer; `strobe-map` itself must not parse YAML — expose `from_value`/`to_value` or plain data as `edit.rs` does for maps).
- As a change: `{"do":"scatter","layer":"things","cells":[…],"tiles":{"tree":5},"empty":8,"apart":true,"seed":7}`. **The seed is always written** by whoever makes the change; the same change gives the same map. Weights are 1 to 100. `apart` (Scatter in the window) leaves a free cell round everything it puts down, corners included. A drag uses one seed, and a cell crossed twice in one stroke stays as it was put the first time.
- Terrain brushes are separate. The looks of one tile (`also`, 935) are never in the map.

## Terrain

935 joins one tile to everything else. Here two special tiles may meet: sand and snow.

- The tile set's column `between` names pairs with a folder: `snow: library/tiles/sand-snow`. The folder has the 14 mixed corner pictures, named by which corners are the *other* tile: `n`, `e`, `ne`, … in the isometric view the four corners of the cell, north first and clockwise.
- A cell belongs to its own tile; at a corner the four cells around it vote, a draw goes to the name that comes first in the tile set. The picture is found when drawing, as in 935: **the rows still say only sand and snow.**
- Three kinds meeting in one cell: the two with most corners are mixed, and the third is left out. `strobe check` notes such cells when a pair has no pictures: "snow meets water at 12,4 and 6 more places, and there are no pictures between them."
- Without `between`, everything is as 935 leaves it.

## Tests

In `crates/strobe-map/tests/brush.rs` and `tests/edges.rs`:

1. 10,000 cells: shares within 2% of the weights; same seed, same map; another seed, another map; with `apart` no two touch, not over a corner either.
2. Each of the 14 corner pictures by a small map of 3 by 3, both views, written out in the test.
3. A draw; three kinds in one cell; the map's edge; a height between two cells (they do not mix, unless a slope joins them).
4. A stroke is one undo step; the file has no picture names after 1,000 random strokes.
5. Brush read/write round trip; weights outside 1–100 are refused with the line.

Done when: `cargo test -q -p strobe-map --all-features`

## Left out

Window tile hand, weights, Save as brush and Terrain brush UI (953), rules written by hand, making mixed pictures, whole maps by recipe.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map --all-features`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
