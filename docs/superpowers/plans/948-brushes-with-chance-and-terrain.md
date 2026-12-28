# Brushes with chance, and terrain
<!-- dangle: depends=935 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `edges.rs` (935), `src/map.tsx`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Paint a forest that does not look like a grid, and sand beside snow with the right tiles between them.

Files: `crates/strobe-map/src/edit.rs`, `edges.rs`, new `src/brush.rs`; `crates/strobe-core/src/maps.rs`; `src/map.tsx`, `src/map.ts`; the template's `maps` skill.

## A brush with chance

- Shift-press more tiles, and all of them are in hand. The pencil, box, fill and line then put one of them on each cell. In the tile's place stands a small list with a weight for each (1 to 100) and **Empty** with its own weight.
- **Scatter** (a switch beside it): leaves a free cell round everything it puts down, so trees do not touch.
- **Save as brush** writes `levels/brushes/<name>.brush.yaml`, and it shows after the stamps:

```yaml
strobe: 1
name: Forest
tiles: {tree: 5, bush: 2, stone: 1}
empty: 8
scatter: true
heights: false
```

- As a change: `{"do":"scatter","layer":"things","cells":[…],"tiles":{"tree":5},"empty":8,"apart":true,"seed":7}`. **The seed is always written** by whoever makes the change; the same change gives the same map. A drag uses one seed, and a cell crossed twice in one stroke stays as it was put the first time.

The looks of one tile (`also`, 935) are something else: they are never in the map. Say so in the skill, in one line each.

## Terrain

935 joins one tile to everything else. Here two special tiles may meet: sand and snow.

- The tile set's column `between` names pairs with a folder: `snow: library/tiles/sand-snow`. The folder has the 14 mixed corner pictures, named by which corners are the *other* tile: `n`, `e`, `ne`, … in the isometric view the four corners of the cell, north first and clockwise.
- A cell belongs to its own tile; at a corner the four cells around it vote, a draw goes to the name that comes first in the tile set. The picture is found when drawing, as in 935: **the rows still say only sand and snow.**
- Three kinds meeting in one cell: the two with most corners are mixed, and the third is left out. `strobe check` notes such cells when a pair has no pictures: "snow meets water at 12,4 and 6 more places, and there are no pictures between them."
- Without `between`, everything is as 935 leaves it.

**Terrain brush** (T): paints with whole 2 by 2 blocks around the corner nearest to the pointer, so no single cells are left that cannot be drawn well.

## Tests

1. 10,000 cells: shares within 2% of the weights; same seed, same map; another seed, another map; with `apart` no two touch, not over a corner either.
2. Each of the 14 corner pictures by a small map of 3 by 3, both views, written out in the test.
3. A draw; three kinds in one cell; the map's edge; a height between two cells (they do not mix, unless a slope joins them).
4. A stroke is one undo step; the file has no picture names after 1,000 random strokes.
5. The window: two tiles in hand, weights, a brush saved and used again; the terrain brush. A picture of a beach and a forest, isometric. **Look closely: no gaps, no wrong corners.**

## Left out

Rules written by hand, making the mixed pictures, whole maps by recipe.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map --all-features` and `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
