# Arranging songs and making new songs on the page
<!-- dangle: depends=362 -->

This is part 2 of the old plan 362. Pattern editing is 362. Do not rewrite it here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx`, `src/patterns.tsx`, `src/studio.ts`, `src/commands.ts`, `crates/strobe-core/src/songs/change.rs`, `ext/strobe-native/src/notes.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Put patterns together into parts below the pattern, make new songs that already play, and finish the page's keys and rules.

## Files

- `src/music.tsx`, `src/patterns.tsx`
- `src/studio.ts`, `src/commands.ts`
- `crates/strobe-core/src/songs/change.rs` — new commands needed by arranging/new song, with examples
- `ext/strobe-native/src/notes.rs`, `lib.rs` if needed
- `docs/design/window.md`
- `Songs.test.tsx`

## Below, the song

Parts across, rows down, blocks as in 360/974.

- Drag a pattern from the list at the left into a part; drag a block to another part, with Ctrl to copy; Delete takes it out of the part, not out of the file.
- Drag the edge of a part to change its bars. The plus after the last adds a part. Double click a name to change it. Drag parts to change their order.
- With a block selected, the panel shows Up or down (half steps), Loudness, From bar, To bar.
- A pattern used in three places changes in all three; the block's menu has **Make this one its own**.

**List at the left:** instruments, and under each its patterns. Plus on an instrument makes a pattern; "Add an instrument" opens the "Plays as" menu (975), where each is heard when pressed.

**Panel, nothing selected:** Tempo, Beats, Key, Swing, and At the end (Again from the start, Again from…, Ends).

**New song** (File, New, and the plus of Files): 4 bars, 110, A minor, an empty tune with a square wave, a bass and a simple beat that already plays. An empty page helps nobody.

## Rules

- **One drag is one step of undo and one command of 971.** The page never writes the file in another way. New commands go there with their example, so agents have them too.
- Overlapping notes of different length (from 362) stay "tune 2" as one row.
- Changes are heard without a stop: new notes count from the next tenth of a second (`now` of 343's singer).
- A locked place does not change: pointer shows the lock, one press says "Locked. Unlock".
- **Mark…** asks "What should be different?" and writes the mark. (Agents in the window are 364 and are not landed; do not send it anywhere here.)
- Loop: drag in the bar numbers to mark a stretch. Space plays from the line. Ctrl+D copies the selection right behind itself. No function keys.
- A `.mid` cannot be changed: the first try says "A MIDI file stays as it is. Make a song of it?" with the button.

## Tests

Extend `Songs.test.tsx` with real presses:

- New song: the file has 4 bars, 110, A minor, a square tune, bass and beat; it plays.
- Add a second part; drag a pattern into it; drag it to another part with Ctrl; Delete takes a block out of the part but not the file.
- Select a block and raise it twelve half steps; change Loudness/From/To; Make this one its own creates a copy.
- Drag a part edge, add a part, double-click rename, drag to reorder; undo each.
- Loop by dragging bar numbers; Space plays from the line; Ctrl+D copies the selection.
- Mark writes the mark after asking "What should be different?".
- Write the whole new song, save, read the file and compare with the exact text written out in the test; undo all the way back to the same bytes; hand comments stay in a test fixture.
- Lock holds against each arrangement tool.
- An outside change while a drag is going on: the drag is given up, the outside change stays, and it says so.
- Save pictures: a new song, 5 parts and 9 patterns, a window 900 points wide; leave paths for a person; do not claim to have judged them.
- 60 pictures a second while dragging in a song of 5,000 notes in a release build. Print the time.

Run with `bin/hidden nsh test --target linux Songs.test.tsx`.

## Left out

Playing in from the computer's keys or a MIDI keyboard, recording, `echo`, automation, showing the score, agents (364), sound page (305).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Songs.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
