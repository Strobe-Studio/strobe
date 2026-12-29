# Edges in the map window
<!-- dangle: depends=935 -->

This is part 2 of the old plan 935. Engine rules, drawing, checks and example assets are 935. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edges.rs`, `src/map.tsx`, `src/map.ts`, `Map.test.tsx`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Show edge tiles in the tile panel and give a small page for filling the missing edge pictures.

## Files

- `src/map.tsx`, `src/map.ts`
- `Map.test.tsx`
- the template's `maps` skill — one line about tile edges and the Edges page

## In the window

- Tiles with edges show their `nesw` picture, or the first there is, with a small corner mark.
- **Edges** in the tile's menu opens a small page: the 16 or 47 places as a grid with small drawings of what each stands for, filled where a picture is there.
- Dropping a picture on a place copies it into the folder under the right name.
- Pressing an empty place makes a picture of the tile's size and opens it, with its neighbours' pictures faintly around it as a guide.

## Tests

Extend `Map.test.tsx`:

- Open a tile's Edges page: filled and empty places are shown for a `sides` tile and a `blob` tile.
- Drop a picture on an empty place: the file is copied into the folder under the exact edge name.
- Press an empty place: a picture of the tile's size is created and opened with the neighbour guides.
- A tile with edges shows the `nesw` picture or the first there is, with the corner mark.
- Save a screenshot of the Edges page for a person; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Changing edge rules by hand, edges between special tiles (948), drawing missing pictures with AI.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
