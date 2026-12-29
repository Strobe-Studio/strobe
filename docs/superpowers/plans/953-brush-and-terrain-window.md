# Brushes with chance and terrain: window
<!-- dangle: depends=948 -->

This is part 2 of the old plan 948. Random scatter and terrain mixing rules are 948. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `brush.rs`, `edges.rs`, `src/map.tsx`, `src/map.ts`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Use multi-tile brushes with weights and Scatter on the map page, save them as brushes, and paint terrain with the Terrain brush.

## Files

- `src/map.tsx`, `src/map.ts`
- `Map.test.tsx`
- the template's `maps` skill — one line each: `also` looks are never in the map; brushes and Terrain brush are how to paint them

## In the window

- Shift-press more tiles, and all of them are in hand. The pencil, box, fill and line then put one of them on each cell.
- In the tile's place stands a small list with a weight for each (1 to 100) and **Empty** with its own weight.
- **Scatter** (a switch beside it): leaves a free cell round everything it puts down, so trees do not touch.
- **Save as brush** writes `levels/brushes/<name>.brush.yaml`, and it shows after the stamps.
- **Terrain brush** (T): paints with whole 2 by 2 blocks around the corner nearest to the pointer, so no single cells are left that cannot be drawn well.
- `also` looks of one tile are never put into the map; say that in the skill so agents do not confuse them with brushes.

## Tests

Extend `Map.test.tsx`:

- Two tiles in hand, set weights and Empty, paint a stroke; the file has the right tile counts and no picture names; undo is one step.
- Scatter leaves no two tiles touching, including diagonally.
- Save as brush writes `levels/brushes/<name>.brush.yaml`; after reload it shows after the stamps and can be used again with the same seed pattern.
- Terrain brush paints 2 by 2 blocks around the corner nearest the pointer; painting sand next to snow gives the mixed corner pictures when drawing.
- Save a picture of a beach and a forest, isometric, for a person; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Rules written by hand, making mixed pictures, whole maps by recipe, Tiled import (955–958).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
