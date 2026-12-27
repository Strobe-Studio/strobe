# The page for a sound made of layers
<!-- dangle: depends=303,360 -->

Read first: `AGENTS.md`, `docs/design/window.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx` and the shared top row (360). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A `.sound.yaml` opens as a page where a person sees every layer, moves it, changes it and hears it at once. Picture: `docs/design/ui-mockup.html#layers`.

Files: `crates/strobe-core/src/layered.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, new `src/layers.tsx`, `src/panes.tsx`, `src/tabs.ts`, `src/commands.ts`; `docs/design/window.md`; new `Layers.test.tsx`.

## The page

- **Top row,** shared with the song page: Play, loop, time, then **Ten in a row**: ten plays 0.4 s apart, each another version, as a game does it.
- **Rows** of 76 points on one line of time: at the left a dot in the layer's colour, its name, where it is from in grey (`source`, else the file's name, or "Made from waves"), and Locked. At the right its wave, as loud as it is in the mix. Colours in the order `#f97316 #ffcf3f #8fb4ff #22c55e #a78bfa #f472b6`.
- Drag the wave: `at`. Drag its two ends: `start` and `end`. A round grip at each top corner: the fades. The time stands beside the pointer. Ctrl with the wheel zooms time, "Fit" goes back.
- Pointing at a row shows two small buttons, Silent and **Only this one** (not saved). A locked row does not drag; its menu has Unlock. The menu also has Rename, Another take…, Show the recording, Delete.
- **The echo** of the place is the last row, drawn from what is worked out. It cannot be dragged; a press shows the whole sound at the right.
- **Add a layer:** From a file, Make from waves. Files dropped on the page become layers. Record appears here when 330 is there, Ask AI with 306: until then neither is shown.

A drag is one step of undo, through `SoundEditor` (303). While dragging, the sound is made anew in the background; what plays is changed over at the same place with a fade of 20 ms. A change made outside is shown and heard within a second.

## The right panel

**The layer:** Sound (a press picks another), Take (1, 2, 3, +; hearing one chooses it for listening only), Starts at, Volume in %, Pitch, Varies by, then **Deep to bright**: a curve with two grips for `above` and `below`, from 20 to 20,000 Hz in even steps to the ear. For a wave: Wave, From, To, Length in place of Sound and Take.

**Whole sound:** Volume, Punch, Place (a menu), Echo, Distance in m, Varies by.

**Used by:** scenes, clips, code and tables that name it.

## Settings and commands

`COMMANDS`: `sound-ten`, `layer-silent`, `layer-only`, `layer-delete`, each with what does the same outside (303). No new setting.

## Tests

- Window, with a sound of three recordings written by the test and one wave: open, picture; drag `body` by 50 ms and find it in the file, one undo; the curve; Silent, Only this one; a locked row; a file dropped in; a file changed from outside; a broken file: its mistake with the line and Show as text.
- Twelve layers: one picture under 8 ms in a release build.
- Compare the picture with the mockup.
- Nobody listened: say so.

## Left out

Recording (330), asking AI and comparing Old with New (306), more effects, a place chosen by the map.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Layers.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
