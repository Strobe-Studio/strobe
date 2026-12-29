# Picture layers and groups in the map window
<!-- dangle: depends=946 -->

This is part 2 of the old plan 946. Format, drawing and game code are 946. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `ext/strobe-native/src/map.rs`, `src/map.tsx`, `crates/strobe-core/src/maps.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Make and arrange groups of layers and picture layers on the map page, and show the game-code one-liner in the maps skill.

## Files

- `ext/strobe-native/src/map.rs` if needed
- `src/map.tsx`
- `Map.test.tsx`
- the template's `maps` skill — add the `m.group("upstairs").visible = false` roof example

## In the window

- Layers shows groups as rows that fold, with eye and lock. Dragging a layer into one puts it there. New layer has a small arrow: Tiles, Picture, Group.
- A picture layer is dragged with the Pick tool; its settings (show, at, follow, repeat, opacity, tint) stand in Properties.
- Moving to a hidden group's layer shows the group while one works in it.

## Tests

Extend `Map.test.tsx`:

- Make a group, drag a layer into it, fold it, hide it, undo each; read the file to confirm `group`/`hidden` and the layer order.
- New layer arrow offers Tiles, Picture and Group; a Picture layer gets `show`, is draggable with Pick, and painting on it shows the refusal.
- Move to a layer of a hidden group: the group is shown while working in it.
- Save a picture of the layers panel and a map with a picture layer for a person; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Groups in groups, stairs and ways between floors, filters, edges (935), brushes (948).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
