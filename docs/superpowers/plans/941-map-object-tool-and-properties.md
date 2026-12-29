# Map objects: Object tool, Properties and list
<!-- dangle: depends=940 -->

This is part 2 of the old plan 940. Format and checks are 940. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/library.md` (settings), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `src/map.tsx`, `src/map.ts`, `ext/strobe-native/src/map.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 120 is not landed in this chain.** If there is no shared component for a clip's settings, make `src/fields.tsx` here for all types of plan 060, so 120 can take it over later. Do not wait for 120.

## Goal

Put down objects and areas, move and select them, edit their names/settings/data, see links, and find them in a list.

## Files

- `ext/strobe-native/src/map.rs` (if new pointer/state fields are needed)
- `src/map.ts`, `src/map.tsx`
- new `src/fields.tsx` if no shared settings component exists (see above)
- `Map.test.tsx`
- the template's `maps` skill — one short section on objects, areas and links

## The Object tool (O)

- A press on an object selects it; Shift adds; a drag on empty ground makes a box. Clips can be dropped on the map from Files (Library is plan 100, not landed); with the tool in hand, a press on empty ground puts another of the last one.
- A drag moves. Places snap to the middle of cells; with Alt, to nothing; with Shift, to halves. An object stands on the ground of its cell by itself; its `high` is only what is added.
- Arrow keys move by one cell: up is a smaller row in both views. Ctrl+D doubles. Delete removes.
- `A` then a drag makes an area. Areas show as a thin violet outline on the ground with their name. A place of one cell is made by a press without a drag, and looks as 922 shows it.
- Links show as thin curved lines with a small arrow, for the selected object only, both ways.

## Properties

For one object: **Name**; **Place** (column, row, height); **Settings** of its clip, with the same fields as an instance on the stage (use the existing component, or `src/fields.tsx`, do not write another); **For the game**: the rows of `data`, each a name and a value, and Add. The kind of value follows from what is typed: yes and no, number, text, or a link. For a link there is a small target button: press it, then press the object on the map. For several objects: only what they share, and a change goes to all.

The panel `Tiles` gets a second page, **Objects**: a list with picture, name and place, and a search. A press selects and brings it into view. This finds things on large maps.

## Tests

Extend `Map.test.tsx`:

- Pointer on an object that stands behind a house: the house covers it, so Pick takes the house's tile; the Object tool takes the object.
- Put a clip with settings on the map, change its color in Properties, see it in the saved file and in the picture; save the picture for a person.
- Make an area with A+drag over two cells: its `covers` and position are written; drag it and undo.
- Arrow keys move one cell; Ctrl+D doubles with a new id and same settings; Delete removes; each undo returns the old file content.
- A link shows as a line when its object is selected; after removing the target, Properties shows it in red with "gate-1 is gone"; undo brings it back.
- The Objects page lists objects, search narrows it, pressing brings the object into view.
- 5,000 objects: selecting and dragging stays under 8 ms for each move in a release build. Print it.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Typed settings and kinds (942–945), paths (944–947), picture layers/groups (946–949), edges (935), brushes (948).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
