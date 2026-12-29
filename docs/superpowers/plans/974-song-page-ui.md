# Song page: notes, parts and tracks
<!-- dangle: depends=360 -->

This is part 2 of the old plan 360. Engine is 360; instrument menu/download is 975; changing notes is 362/976. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/music.tsx` if present, `src/studio.ts`, `ext/strobe-native/src/notes.rs`, `crates/strobe-core/src/tuning.rs` (360), `crates/strobe-core/src/layered.rs`? no. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A song opens as a page to see its notes and parts, hear it, and choose what plays them. Both `.song.yaml` and `.mid` open here. One page for music, not two.

## Files

- new `src/music.tsx`
- new `src/sound.tsx` — shared top row (used later by 305/977)
- `src/panes.tsx`
- `docs/design/window.md`
- new `Music.test.tsx`

## For a song file

- **Parts** along the top of the grid, under the bar numbers: each a block with its name, as wide as its bars. A press goes there. Double click plays that part round and round.
- **Rows** under the notes, 24 points each: the patterns of each part as blocks in the colour of their instrument, with name and what was added ("tune +12"). A pattern that begins again shows a thin line at each beginning. At most 6 rows are seen at once, then it scrolls.
- Marks show as a small flag over their bars, with the words when pointed at; locked places have a small lock and a fine hatching.
- The instruments of the file are the tracks below. Volume, "Plays as" and Silent are written into the song file with the commands of 971, for a `.mid` into the file beside it (360).
- Mistakes of 341 stand in one line at the bottom, "tune, bar 2 is 1/8 too long", with Open, which shows the text at that line.
- The tab's menu has **Show as text**, and for a `.mid` **Make a song of it** (972), which opens the new file.
- A file changed from outside, such as by an agent, is shown and heard within a second, at the same place.

## The page

- **Top row** from `src/sound.tsx`: Play, loop, the time as "Bar 3 of 16" with the seconds in grey after it.
- **Tracks:** a row of buttons under it, one for each: a dot in the track's colour and its name. Press to bring it to the front. A muted one is crossed out in grey. Colours in this order, then again from the first: `#ffcf3f #22c55e #8fb4ff #f472b6 #f97316 #a78bfa`.
- **The grid:** at the left a small keyboard, 48 points wide, with C written on each octave. Rows of 12 points, those of black keys a little darker. Bars as lines, beats as weaker ones; above it the bar numbers. Notes are rounded bars: the track in front in its colour, brighter for stronger ones; the others at 25 %, behind. No names in the notes.
- Along the bottom, 48 points: the strength of each note of the front track as thin upright lines.
- The playhead goes over all of it, and the page follows it while playing, one page at a time. Press the ruler above to put it there.
- Wheel moves up and down, with Shift in time, with Ctrl zooms time. At first the view shows all notes of the front track in height and 8 bars in width.
- Pointing at a note shows "E4, strength 90, bar 3" at the bottom right.
- For drums the rows have names ("Bass drum", "Snare", "Closed hi-hat") in place of keys, only those that are used.
- Pressing a note plays it. Do not add words about what is missing.

## The right panel (this part)

**Song:** Volume, Fade in, Fade out, Pitch; Tempo "120" and Time "4/4" as plain text; "Back to the original" when something is set.

**Track,** for the one in front: Name; **Plays as** menu with "Simple waves" (Square wave, Pulse, Triangle, Saw, Sine, Noise) — the real instrument groups and download are added in 975; a "A SoundFont from this project" entry; Volume in %, Silent (a switch), "Only this one" (a switch that is not saved). Choosing a wave plays three notes with it (for drums: four). The menu stays open so several can be tried; Enter keeps, Escape goes back.

Playing uses 360: a changed track makes a new `Take` in the background; the old one plays on until it is ready, then changed over at the same place with a 20 ms fade. While it is being made for longer than 0.3 seconds, the row shows "Getting it ready…".

## Tests

In `Music.test.tsx`:

- Write a small song from the test (melody, bass, drums, 8 bars). Open it, save a picture; bring the bass to the front, save a picture.
- Choose Triangle for a track; Silent; undo; each is written into the file and comments stay.
- Press the second part and hear from there (playhead moves).
- Play and see the playhead move.
- A file changed from outside refreshes within a second at the same place.
- A `.mid` opens and **Make a song of it** creates and opens a `.song.yaml`.
- A song with a mistake in one bar shows the mistake line; Open shows the text at that line.
- Save screenshots for a person; do not claim to have judged them.
- `note_at` and 100,000-note performance are tested in 360.

Run with `bin/hidden nsh test --target linux Music.test.tsx`.

## Left out

Real instrument groups, auditioning real instruments and the Get them download (975); changing notes and parts (362, 976); a keyboard to play; showing the score; recording from a MIDI keyboard.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Music.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
