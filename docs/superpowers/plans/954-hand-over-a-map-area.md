# Maps by agents: hand over an area in the window
<!-- dangle: depends=950 -->

This is part 2 of the old plan 950. Commands and the maps skill are 950. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/map.tsx`, `crates/strobe-core/src/notes.rs` (074), `crates/strobe-core/src/maps.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Let a person select an area of a map and hand it to an agent, as a clipboard prompt or as a note, and let an outside change be undone in one step.

## Files

- `src/map.tsx`
- `Map.test.tsx`
- `crates/strobe-core/src/notes.rs` or `maps.rs` only if an area note command is missing; add a test there
- `docs/design/maps.md` only if the menu wording needs correcting

## In the window

Select an area with M, then right press: **Copy for an agent**. It puts on the clipboard, ready to paste into any agent:

```
In levels/hill.map.yaml, fill in columns 10 to 20, rows 4 to 12.
Change nothing outside. Read the skill in .agents/skills/maps first.
See it with: strobe map look levels/hill.map.yaml --area 10,4,20,12
What I want: 
```

**Note** in the same menu makes a note of the area (`cells`, 074), which agents find with `strobe notes`. The open map takes in the change from outside as one undo step (930 already has this), so Undo gives the old area back.

## Tests

Extend `Map.test.tsx`:

- Select an area with M and right-click Copy for an agent; the clipboard text matches exactly the four lines above with the map path and area numbers.
- Right-click Note on an area writes a note with `on: {cells}` for that box; the map shows the area's outline; undo removes the note.
- Apply an outside edit to the map file while the map is open and clean; the change appears and one Undo returns the old area.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Generating maps by recipe, the CLI commands (950), making tiles themselves.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
