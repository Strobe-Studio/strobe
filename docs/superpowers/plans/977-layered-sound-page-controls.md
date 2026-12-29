# Layered sound page: right panel, actions and wave layers
<!-- dangle: depends=305 -->

This is part 2 of the old plan 305. Rows, dragging and playback are 305. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/window.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/layers.tsx`, `src/commands.ts`, `crates/strobe-core/src/layered/change.rs` (963), `crates/strobe-cli/src/tools.rs` (303/963). Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Finish the layered sound page: the right panel edits layer and whole-sound settings, the wave layer fields, Used by, and the page's commands.

## Files

- `src/layers.tsx`, `src/commands.ts`, `src/panes.tsx` if needed
- `crates/strobe-core/src/layered/` only if a missing state/field is needed; add a test
- `Layers.test.tsx`
- `docs/design/window.md` if a command or key is added

## The right panel

**The layer:**

- Sound (a press picks another), Take (1, 2, 3, +; hearing one chooses it for listening only), Starts at, Volume in %, Pitch, Varies by.
- **Deep to bright:** a curve with two grips for `above` and `below`, from 20 to 20,000 Hz in even steps to the ear.
- For a wave: Wave, From, To, Length in place of Sound and Take.

**Whole sound:** Volume, Punch, Place (a menu), Echo, Distance in m, Varies by.

**Used by:** scenes, clips, code and tables that name it.

All edits go through `SoundEditor` (963) with undo, and comments stay.

## Settings and commands

`COMMANDS`: `sound-ten`, `layer-silent`, `layer-only`, `layer-delete`, each with what does the same outside (303/963). No new setting.

## Tests

Extend `Layers.test.tsx`:

- The curve drags `above`/`below` and the values are written to the file; undo restores them.
- Edit each layer field (sound, take, at, volume, pitch, vary) and each whole-sound field (volume, punch, place, echo, distance, vary) from the right panel: the file changes and undo restores; comments stay.
- Wave layer: Wave, From, To and Length are shown instead of Sound/Take and write to the file.
- Used by lists the scenes/clips/code/tables that name the sound.
- Each of the four commands does the same as the page button/menu and is listed with examples that run.
- Save a screenshot of the right panel for a person; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Layers.test.tsx`.

## Left out

Recording (330), asking AI/compare (306), more effects, a place chosen by the map, sound page (305 already does rows).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Layers.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
