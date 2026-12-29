# Kinds in the map window
<!-- dangle: depends=943 -->

This is part 3 of the old plan 942. Engine file/values are 942; checks/commands are 943. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/library.md` (settings), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/kinds.rs`, `ext/strobe-native/src/map.rs`, `src/map.tsx`, `src/fields.tsx` (from 941 or earlier). Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Show kinds in the Objects page, show typed fields in Properties with reset-to-kind dots, let a person make a kind from an object, and open the kinds file.

## Files

- `ext/strobe-native/src/map.rs`
- `src/map.tsx`
- `Map.test.tsx`
- the template's `maps` skill
- `docs/design/maps.md` only if a description needs correcting

## In the window

- The panel's page **Objects** (941) begins with the kinds, each with its picture and `says`. A press takes one in hand; a press on the map puts it down.
- Properties of an object show a field for each entry of `data`, by its type: a switch, a number with its limits, a list to choose from, a colour, the target button for a link. A value that differs from the kind has a dot; a press on the dot puts it back. Values the kind does not have stay below, as in 941, and are kept.
- **Make a kind of this** in the object's menu: asks for a name, writes the object's look and data into `kinds.yaml`, and the object then keeps only its place.
- **Open the kinds** opens the file as text.
- Changing `kinds.yaml` while a map is open changes the map's page and its fields within a second (via 942's `live.rs`).
- A page to edit kinds is left out: the file is short.

Add to the template's `maps` skill, in a few lines: put down a kind on the Objects page, fill its typed fields, reset a field with the dot, and use **Make a kind of this**.

## Tests

Extend `Map.test.tsx`:

- Put down two starts from the Objects page; change `side` of one in Properties; the field shows the dot; pressing the dot removes the override from the file; undo restores it.
- **Make a kind of this** writes the kind into `levels/kinds.yaml` and the object in the map keeps only its place; read both files.
- Editing `levels/kinds.yaml` from outside updates the Objects page and the fields within a second.
- **Open the kinds** opens the text at that file.
- Save screenshots of the Objects page and of Properties for a person; do not claim to have judged them.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

A page to edit kinds, kinds with their own code, tile types (their columns are the tile set's), paths (944–947), picture layers/groups (946–949).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
