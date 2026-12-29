# Layered sound page: rows, dragging and playback
<!-- dangle: depends=964,975 -->

Carries out the timed-layer part of the layered sound page in `docs/design/window.md` and `docs/design/sound-and-tables.md`.

This is part 1 of the old plan 305. The right panel, curve, wave fields and commands are 977. Do not write them here.

Read first: `AGENTS.md`, `docs/design/window.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx`, `src/sound.tsx` (shared top row), `crates/strobe-core/src/layered/` (302–303, 961–964), `ext/strobe-native/src/lib.rs`, `src/studio.ts`, `src/tabs.ts`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plans 330 (recording) and 306 (Ask AI) are not landed.** Do not show Record or Ask AI on the page.

## Goal

A `.sound.yaml` opens as a page where a person sees every layer, moves it, changes its timing/fades and hears it at once. Picture: `docs/design/ui-mockup.html#layers`.

## Files

- `crates/strobe-core/src/layered/mod.rs` (or `layered.rs`) and `ext/strobe-native/src/lib.rs` for the state and commands the page needs
- `src/studio.ts`
- new `src/layers.tsx`
- `src/panes.tsx`, `src/tabs.ts`
- `docs/design/window.md`
- new `Layers.test.tsx`

## The page

- **Top row** from `src/sound.tsx` (shared with the song page): Play, loop, time, then **Ten in a row**: ten plays 0.4 s apart, each another version, as a game does it.
- **Rows** of 76 points on one line of time: at the left a dot in the layer's colour, its name, where it is from in grey (`source`, else the file's name, or "Made from waves"), and Locked. At the right its wave, as loud as it is in the mix. Colours in the order `#f97316 #ffcf3f #8fb4ff #22c55e #a78bfa #f472b6`.
- Drag the wave: `at`. Drag its two ends: `start` and `end`. A round grip at each top corner: the fades. The time stands beside the pointer. Ctrl with the wheel zooms time, "Fit" goes back.
- Pointing at a row shows two small buttons, Silent and **Only this one** (not saved). A locked row does not drag; its menu has Unlock. The menu also has Rename, Another take…, Show the recording, Delete.
- **The echo** of the place is the last row, drawn from what is worked out. It cannot be dragged; a press shows the whole sound at the right.
- **Add a layer:** From a file, Make from waves. Files dropped on the page become layers.
- A drag is one step of undo, through `SoundEditor` (963). While dragging, the sound is made anew in the background; what plays is changed over at the same place with a fade of 20 ms. A change made outside is shown and heard within a second.
- A broken file shows its mistake with the line and **Show as text**.
- Nobody listened: say so in the report.

## Tests

In `Layers.test.tsx`, with a sound of three recordings written by the test and one wave:

- Open, save a picture; drag `body` by 50 ms and find it in the file, one undo; save a picture of the dragged state.
- Silent and Only this one act on playback and only Silent is saved; undo restores.
- A locked row does not drag; its menu offers Unlock; unlock allows dragging.
- A file dropped on the page becomes a layer and is written.
- A file changed from outside is shown and heard within a second.
- A broken file shows its mistake with the line and **Show as text** opens the text at that line.
- Twelve layers: one picture under 8 ms in a release build. Print it.
- Save a screenshot and leave its path for a person to compare with the mockup; do not claim to have judged it.

Run with `bin/hidden nsh test --target linux Layers.test.tsx`.

## Left out

Right panel, Deep to bright curve, wave fields, Used by, page commands (977); recording (330); asking AI and Old/New (306); more effects; a place chosen by the map.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Layers.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
