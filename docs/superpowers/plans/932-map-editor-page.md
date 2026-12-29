# Map editor page: tools, layers, tiles and properties
<!-- dangle: depends=931 -->

This is part 3 of the old plan 930. Engine is 930, view/state 931, extras 933. Do not write them here.

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `docs/design/window.md`, `docs/design/maps.md`, `src/map.tsx`, `src/map.ts`, `src/studio.ts`, `src/tabs.ts`, `src/tools.tsx`, `src/pages.tsx`, `src/commands.ts`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Turn the map page that 922 made into the editor page: tools, layers, tiles, properties, keys and saving.

## Files

- `src/map.tsx` — page, tools, properties, tiles
- `src/map.ts`
- `src/pages.tsx`, `src/tools.tsx`, `src/commands.ts`, `src/tabs.ts`, `src/icons.tsx` — joining it in
- `docs/design/window.md` — a row in the table of views, and the keys
- `Map.test.tsx`
- `crates/strobe-core/src/maps.rs` and `crates/strobe-core/tests/maps.rs` only if a missing engine command is found; add a test for it

## Page layout

As scenes: the canvas in the middle, tools at the left (only the ones listed), Properties at the right. No timeline. Instead, at the bottom, two parts with the same look as the timeline:

- **Layers,** 220 wide: name, eye, lock, drag to reorder, double press to rename, New layer. As in the timeline's rows.
- **Tiles:** every tile of the set as a picture of 48 by 48 with its name below; a field to search; the one in hand has the accent outline. A press takes it. Pictures come from the existing painter in 922 (plan 100 is not landed). A menu behind a dots button: **Open the tile set** (opens the table). (Add tile is in 933.)

Properties with nothing selected:

- **Map:** columns, rows; Resize asks where the old map goes, with nine squares.
- **View:** Square or Isometric, tile width and height, Step up, presets 64 × 32, 128 × 64, 32 × 16, 32 × 32.
- **Tile set:** which file.

With a selected cell: its tiles by layer, its height, and the tile's columns from the table, to read.

## Keys

| Key | Tool |
|---|---|
| B | Pencil |
| R | Box; Alt: outline only |
| N | Line |
| G | Fill; Alt: all of this tile |
| E | Eraser |
| I | Pick; also Alt with the pencil. Takes the layer too |
| M | Select area; then Ctrl+C, Ctrl+X, Ctrl+V, Delete (clipboard/stamp actions in 933) |
| U | Height: press raises by one, Alt lowers, a drag makes level with the first cell |
| H, Z | Pan, Zoom (as 922 has them) |
| 1 to 9 | Pick a layer |

Check every key against `src/commands.ts` and `docs/design/window.md`; keys of the scene are off while a map is in front. Do not add function keys. (Object tool `O` is 941; stamps and Save as stamp are 933.)

## Tests

Extend `Map.test.tsx`:

- Open the example map, pick water, draw three cells, undo, fill, save, and read the file.
- A screenshot at 1500 by 920 and at 1000 by 640; leave the paths for a person. Do not claim to have judged them.
- Turn the same map to square in Properties: the rows in the file are the same.
- Pick a layer with the number key; double-press a layer name to rename it and find the new name in the file; hide a layer with the eye and confirm the view asks for it hidden.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

New map/tileset, Add tile/drop, stamps/clipboard hand, in-scene open, Play, notes, conflict prompt (933), objects (940–945), edges (935), brushes (948).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
