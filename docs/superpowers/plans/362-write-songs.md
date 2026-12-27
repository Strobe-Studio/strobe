# Make and change songs on the page
<!-- dangle: depends=360 -->

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx` and `ext/strobe-native/src/notes.rs` (360), `crates/strobe-core/src/songs/change.rs` (342). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Somebody who has never made music has a loop they like after ten minutes. The example for how simple it should be is Bosca Ceoil: short patterns, put together below. Whatever is done here is written into the `.song.yaml`, so an agent goes on from it, and the other way round.

Files: `src/music.tsx`, new `src/patterns.tsx`, `src/studio.ts`, `src/commands.ts`; `ext/strobe-native/src/notes.rs`, `lib.rs`; `crates/strobe-core/src/songs/change.rs`; `docs/design/window.md`; new `Songs.test.tsx`.

## Two halves

**Above, one pattern.** Pressing a block below, or a name in the list, shows it large, with only its own bars. The others of the same moment are dim behind it.

- **Pencil (B):** a press sets a note as long as the last one; a drag to the right makes it longer; a press on a note takes it away. **Select (V):** a press picks, a drag moves, the last 6 points stretch it, a drag on empty ground makes a box, Shift adds.
- **Only the notes of the key** have rows at first, so little sounds wrong. A switch at the left, "All notes", shows the rest; notes outside the key are always shown when they are there. An arrow up goes to the next note of the key, with Alt by a half step, with Shift by an octave.
- **Grid** as a menu: 1/4, 1/8, 1/16, 1/32, thirds of 1/4 and 1/8. Notes always land on it.
- Moving a note plays it shortly, with the instrument, at most 12 a second.
- **Strength** at the bottom: a press on a note's line goes through soft, plain, loud.
- **Drums** have rows with names and a square for each sign: press to switch, drag to paint, Shift for a loud one.
- **Chords:** a menu with the seven chords of the key by name. Choosing one and pressing a bar sets it. In the file it is written by name.
- Bars: a plus at the end adds one; the right-click menu on a bar number has Copy, Paste, Repeat, Empty, Lock, Mark….

**Below, the song.** Parts across, rows down, blocks as in 360.

- Drag a pattern from the list at the left into a part; drag a block to another part, with Ctrl to copy; Delete takes it out of the part, not out of the file.
- Drag the edge of a part to change its bars. The plus after the last adds a part. Double click a name to change it. Drag parts to change their order.
- With a block selected, the panel shows Up or down (half steps), Loudness, From bar, To bar.
- A pattern used in three places changes in all three; the block's menu has **Make this one its own**.

**List at the left:** instruments, and under each its patterns. Plus on an instrument makes a pattern; "Add an instrument" opens the "Plays as" menu, where each is heard when pressed.

**Panel, nothing selected:** Tempo, Beats, Key, Swing, and At the end (Again from the start, Again from…, Ends).

**New song** (File, New, and the plus of Files): 4 bars, 110, A minor, an empty tune with a square wave, a bass and a simple beat that already plays. An empty page helps nobody.

## Rules

- **One drag is one step of undo and one command of 342.** The page never writes the file in another way. New commands that are needed go there, with their example, so agents have them too.
- Overlapping notes of different length cannot stand in one pattern: the page then puts the note into a second pattern of the same instrument in the same row, "tune 2", and shows both as one.
- Changes are heard without a stop: the new notes count from the next tenth of a second (`now` of 343's singer if it is there; else a new `Take` as in 360).
- A locked place does not change: the pointer shows the lock, and one press on it says "Locked. Unlock".
- **Mark…** asks "What should be different?" and writes the mark. With agents in the window (364) the same field sends it.
- Loop: drag in the bar numbers to mark a stretch. Space plays from the line. Ctrl+D copies the selection right behind itself. No function keys.
- A `.mid` cannot be changed: the first try says "A MIDI file stays as it is. Make a song of it?" with the button.

## Tests

- Window, with real presses: a new song; set four notes, make one longer, move one, take one away; a chord; the beat; a second part; drag a pattern into it; twelve half steps up; play; save; **read the file and compare it with the text written out in the test.** Undo all the way back to the same bytes.
- Comments put into the file by hand are still there after all of it.
- A lock holds against each tool. An overlap makes "tune 2".
- An outside change while a drag is going on: the drag is given up, the outside change stays, and it says so.
- Pictures: a new song, the drums, a song of 5 parts and 9 patterns, a window 900 points wide. Look at them as somebody who has never made music.
- 60 pictures a second while dragging in a song of 5,000 notes in a release build. Print the time.

## Left out

Playing in from the computer's keys or a MIDI keyboard, recording, `echo`, automation, showing the score, agents (364).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Songs.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
