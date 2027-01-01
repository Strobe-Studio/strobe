# Map editor extras: new maps, stamps, Play and notes
<!-- dangle: depends=932 -->

This is part 4 of the old plan 930. Engine is 930, view/state 931, page 932. Do not rewrite them here.

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `docs/design/window.md`, `docs/design/maps.md`, `src/map.tsx`, `src/map.ts`, `src/commands.ts`, `src/files.tsx`, `crates/strobe-core/src/maps.rs`, `crates/strobe-core/src/notes.rs` (074). Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 100 (Library) is not landed.** Use clips and pictures from Files, as the old 930 header says.

## Goal

Finish the map editor window with new maps and tile sets, stamps/clipboard, opening from scenes, Play, notes and conflicts.

## Files

- `src/map.tsx`, `src/map.ts`, `src/commands.ts`, `src/pages.tsx`
- `crates/strobe-core/src/maps.rs`, `crates/strobe-core/tests/maps.rs` if a missing command is needed
- `Map.test.tsx`
- `docs/design/window.md` if a key or command is added

## What this part adds

- **Clipboard and stamps:** Ctrl+C copies the selected area; Ctrl+V takes the copied area in hand as a **stamp**: it follows the pointer, a press puts it down, again and again, Escape lets go. `,` and `.` turn it, Shift+H flips it. **Save as stamp** in the Edit menu writes `levels/stamps/<name>.stamp.yaml` (the `Stamp` of `strobe-map`); stamps show after the tiles, under a small heading.
- **Add tile:** in the tiles dots menu, choose clips or pictures from Files; adds rows with a free letter. Dropping a clip or picture from Files on the map adds it to the tile set and takes it in hand.
- **File, New map:** a name, columns and rows (32 by 32), square or isometric, and a tile set, or a new one. A new tile set gets two plain tiles, grass and water, drawn as small SVGs in `library/tiles/`, so there is something to paint with at once.
- **In a scene:** double press on a map opens it in a tab. **Play** in the map's tab opens the scene that uses it and plays; if several use it, the last one opened. **Starting at a tile** needs game code: with one, Play sends `{"start":[col,row]}` of the selected cell with it (see the 500s for how Play takes a start; if there is no such thing, leave it out and say so in the report).
- **Conflicts:** when the file changed outside with unsaved work, show the conflict and let the person choose Reload (take outside) or Overwrite (keep ours) using the engine commands of 930.
- **Notes** (074): **Note** in the right-click menu of a chosen area makes one with `on: {cells}`; its area has a thin yellow outline. An outside change from an agent is taken into the open map as one undo step (930).

## Tests

Extend `Map.test.tsx`:

- File, New map creates the map file and a new tile set with two SVG tiles; draw one cell with a new tile.
- Copy an area with Ctrl+C, paste as a stamp with Ctrl+V, place it twice, turn it once, Escape; top right says undo once gives the old map. Save as stamp writes `levels/stamps/<name>.stamp.yaml`; the stamp shows in the tiles panel after reload.
- Drop a clip or picture from Files on the map: a tile is added and in hand.
- Double press a map used by a scene opens it in a tab; Play opens the scene (or the report says why the start is left out).
- A note made from a selected area appears in the notes file with `cells`, and the map shows its yellow outline; undo removes it.
- An outside change with unsaved work shows the conflict; Reload and Overwrite each do what 930 says.
- Save pictures of a new map, a stamp in hand and a note for a person; do not claim to have judged them.

## Left out

Objects (940–945), kinds (942–945), paths (944–947), picture layers/groups (946–949), edges (935), brushes (948).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
