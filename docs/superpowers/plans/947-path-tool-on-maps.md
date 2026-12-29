# Paths in the map window
<!-- dangle: depends=944,945 -->

This is part 2 of the old plan 944. Format, geometry, game code and checks are 944. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `crates/strobe-game/src/path.rs`, `ext/strobe-native/src/map.rs`, `src/map.tsx`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Draw, edit and see paths and free shapes on the map page.

## Files

- `ext/strobe-native/src/map.rs` (if new view/state fields are needed)
- `src/map.tsx`, `src/map.ts` if needed
- `Map.test.tsx`
- the template's `maps` skill — one short section on drawing paths

## In the window

- Tool **Path** (P): each press adds a point, in the middle of a cell; Alt: anywhere. Enter or a press on the first point ends it, Backspace takes the last one back, Escape gives it up.
- A chosen path shows its points. Drag one to move it, press the line to add one, Delete removes a point, and with two points left the whole path.
- Drawn as a line on the ground, over hills, in the kind's colour, with small arrows for its direction; filled ones at 15%.
- A kind (942) may say `closed` and `filled`, so the tool already knows what it draws.

## Tests

Extend `Map.test.tsx`:

- Draw a three-point path with P, finishing with Enter; the file has `points` in order with the kind.
- Drag a point, press the line to add a point, Delete a point, Delete the last two points; undo each returns the previous file content.
- A line over a hill in the isometric view follows the ground (check the drawing request/geometry, and save a picture for a person).
- Escape cancels a path in progress; Backspace removes the last point.
- Save a screenshot for a person; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Curves, ways round things, physics with these shapes, picture layers and groups (946–949).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
