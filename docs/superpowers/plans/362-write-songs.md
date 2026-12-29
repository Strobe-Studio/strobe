# Changing a pattern on the song page
<!-- dangle: depends=975 -->

Carries out the pattern half of "Make and change songs on the page" in `docs/design/music.md` and `docs/design/window.md`.

This is part 1 of the old plan 362. Arranging, parts, new song and general rules are 976. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx` (974/975), `crates/strobe-core/src/songs/change.rs` (971), `ext/strobe-native/src/notes.rs` (360). Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A person can edit one pattern of a song by hand — notes, lengths, strength, drums, chords, bars — and every change is written into the `.song.yaml` through commands so an agent can go on from it.

The goal for the whole page: somebody who has never made music has a loop they like after ten minutes. The example for how simple it should be is Bosca Ceoil: short patterns, put together below.

## Files

- `src/music.tsx`
- new `src/patterns.tsx` — the large pattern view and its tools
- `ext/strobe-native/src/notes.rs`, `lib.rs` — hit testing/editing support needed by the pattern view
- `crates/strobe-core/src/songs/change.rs` — add any missing command, with its example
- `docs/design/window.md`
- new `Songs.test.tsx`

## Above, one pattern

Pressing a block below, or a name in the list, shows it large, with only its own bars. The others of the same moment are dim behind it.

- **Pencil (B):** a press sets a note as long as the last one; a drag to the right makes it longer; a press on a note takes it away.
- **Select (V):** a press picks, a drag moves, the last 6 points stretch it, a drag on empty ground makes a box, Shift adds.
- **Only the notes of the key** have rows at first, so little sounds wrong. A switch at the left, "All notes", shows the rest; notes outside the key are always shown when they are there. An arrow up goes to the next note of the key, with Alt by a half step, with Shift by an octave.
- **Grid** as a menu: 1/4, 1/8, 1/16, 1/32, thirds of 1/4 and 1/8. Notes always land on it.
- Moving a note plays it shortly, with the instrument, at most 12 a second.
- **Strength** at the bottom: a press on a note's line goes through soft, plain, loud.
- **Drums** have rows with names and a square for each sign: press to switch, drag to paint, Shift for a loud one.
- **Chords:** a menu with the seven chords of the key by name. Choosing one and pressing a bar sets it. In the file it is written by name.
- Bars: a plus at the end adds one; the right-click menu on a bar number has Copy, Paste, Repeat, Empty, Lock, Mark….

## Rules for editing

- **One drag is one step of undo and one command of 971.** The page never writes the file in another way. Any new command needed goes into `songs/change.rs`, with its example, so agents have it too.
- Overlapping notes of different length cannot stand in one pattern: the page then puts the note into a second pattern of the same instrument in the same row, "tune 2", and shows both as one.
- A locked place does not change: the pointer shows the lock, and one press on it says "Locked. Unlock".
- A `.mid` cannot be changed: the first try says "A MIDI file stays as it is. Make a song of it?" with the button.
- Changes are heard without a stop: use the new notes from the next tenth of a second (`now` of 343's singer).

## Tests

In `Songs.test.tsx`:

- Open a small song fixture written by the test; set four notes, make one longer, move one, take one away; write a chord; edit the beat; change strength; switch the grid; use the key-rows switch and arrow up; each reads back from the file and undo returns the same bytes.
- Comments put into the file by hand stay after all of it.
- A lock holds against each pattern tool; pressing it says "Locked. Unlock".
- An overlap of notes of different lengths creates "tune 2" and shows both as one.
- Save screenshots of the pattern view and drums for a person; do not claim to have judged them.

Run with `bin/hidden nsh test --target linux Songs.test.tsx`.

## Left out

Arranging patterns into parts, left list, song panel, New song, loop/Space, Mark, `.mid` refusal flow and general drag/undo tests (976); keyboard/MIDI recording, `echo`, automation, score, agents (364).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Songs.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
