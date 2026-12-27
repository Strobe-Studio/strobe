# The song page: see and hear a song
<!-- dangle: depends=343,069 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A song opens as a page to see its notes and parts, hear it, and choose what plays them. Both kinds of file open here: `.song.yaml` (`docs/design/music.md`) and `.mid`. There is one page for music, not two. 362 adds changing the notes of song files.

**This plan runs before the sound page (320).** What it needs of 320 it makes itself, as 320 describes it, and 320 will use it: `tuning.rs` with undo for the file beside a sound, `try_out`, `retune` and `at` of the speaker, and the top row of the page as a component. If 320 is there already, use its code.

## For a song file

- **Parts** along the top of the grid, under the bar numbers: each a block with its name, as wide as its bars. A press goes there. Double click plays that part round and round.
- **Rows** under the notes, 24 points each: the patterns of each part as blocks in the colour of their instrument, with name and what was added ("tune +12"). A pattern that begins again shows a thin line at each beginning. At most 6 rows are seen at once, then it scrolls.
- Marks show as a small flag over their bars, with the words when pointed at; locked places have a small lock and a fine hatching.
- The instruments of the file are the tracks below. Volume, "Plays as" and Silent are written into the song file with the commands of 342, for a `.mid` into the file beside it.
- Mistakes of 341 stand in one line at the bottom, "tune, bar 2 is 1/8 too long", with Open, which shows the text at that line.
- The tab's menu has **Show as text**, and for a `.mid` **Make a song of it** (342), which opens the new file.
- A file changed from outside, such as by an agent, is shown and heard within a second, at the same place.

Files: `crates/strobe-core/src/tuning.rs`; `ext/strobe-native/src/lib.rs`, new `src/notes.rs`; `src/studio.ts`, new `src/music.tsx`, `src/sound.tsx` (shared top row), `src/panes.tsx`, `docs/design/window.md`, new `Music.test.tsx`.

## The engine

`tuning.rs` (320) learns the file beside a `.mid`: `SongTuning` with the same undo. Commands: `{"do":"set","volume":0.9}`, `{"do":"track","track":2,"plays":"bass-finger"}`, `"volume"`, `"mute"`, `"name"`; `null` takes a field out.

`Studio.song(path)` gives once what the page needs: length, tempo and bars in short, and for each track `{ track, name, plays, label, volume, mute, notes: number }`. **The notes themselves are not sent to the window.** They are drawn by a GPU renderer `strobe/notes` in `notes.rs`, made like `stage.rs`, with the props `song`, `front` (the track), `from`, `scale` (seconds, points per second), `low`, `high` (keys), `at` (playhead) and `revision`. A file of 100,000 notes must scroll without a stutter.

Playing: `try_out` of 320 with the song's `Take`. A changed track makes a new `Take` in the background; the old one plays on until it is ready, then it is changed over at the same place with a fade of 20 ms. While it is being made for longer than 0.3 seconds, the row shows "Getting it ready…".

**Hear one track:** `from_tracks` of 340.

## The page: src/music.tsx

- **Top row** as on the sound page: Play, loop, the time as "Bar 3 of 16" with the seconds in grey after it.
- **Tracks:** a row of buttons under it, one for each: a dot in the track's colour and its name. Press to bring it to the front. A muted one is crossed out in grey. Colours in this order, then again from the first: `#ffcf3f #22c55e #8fb4ff #f472b6 #f97316 #a78bfa`.
- **The grid:** at the left a small keyboard, 48 points wide, with C written on each octave. Rows of 12 points, those of black keys a little darker. Bars as lines, beats as weaker ones; above it the bar numbers. Notes are rounded bars: the track in front in its colour, brighter for stronger ones; the others at 25 %, behind. No names in the notes.
- Along the bottom, 48 points: the strength of each note of the front track as thin upright lines.
- The playhead goes over all of it, and the page follows it while playing, one page at a time. Press the ruler above to put it there.
- Wheel moves up and down, with Shift in time, with Ctrl zooms time. At first the view shows all notes of the front track in height and 8 bars in width.
- Pointing at a note shows "E4, strength 90, bar 3" at the bottom right.
- For drums the rows have names ("Bass drum", "Snare", "Closed hi-hat") in place of keys, only those that are used.

Pressing a note plays it; changing notes is 362. No words about what is missing.

## The right panel

**Song:** Volume, Fade in, Fade out, Pitch; Tempo "120" and Time "4/4" as plain text; "Back to the original" when something is set.

**Track,** for the one in front: Name; **Plays as**, a menu: "Simple waves" (Square wave, Pulse, Triangle, Saw, Sine, Noise), then the real instruments by group, each group a part that opens; "A SoundFont from this project". Choosing one plays three notes with it (for drums: four). The menu stays open so several can be tried; Enter keeps, Escape goes back. Volume in %, Silent (a switch), "Only this one" (a switch that is not saved).

When the instruments are not installed the groups are grey, with the line: "The recorded instruments are not installed. Run bin/instruments." and the button **Get them**, which runs the same download in the background with "4 of 14 MB", checks the hash, and then goes on without a restart. Put the download in `strobe-core` behind a function that `bin/instruments`'s place and hash agree with; use the HTTP client the workspace has, or `curl` through the system if there is none.

**In a game:** "Adds nothing: waves only." or "Adds 3.8 MB for Piano."

## For 362

`fn note_at(x, y) -> Hit` in `notes.rs` answers which note, and which part of it (body, end, strength), is under a point, and for a song file also its pattern and bar. This page uses it to show and play a note; 362 uses it to change one.

## Tests

- `tuning.rs`: commands and undo for tracks. The `.mid` has the same bytes after all of them.
- A song file with two parts, a mark, a lock and a mistake in one bar: a picture; press the second part and hear from there (the playhead); Silent is written into the file and its comments stay; the file changed from outside; a `.mid` made into a song.
- `note_at` at the body, the end, the strength line, between two notes, and where notes of two tracks lie on each other (the front one wins).
- 100,000 notes: one picture under 8 ms in a release build. Print it.
- Window (`Music.test.tsx`): a small song written by the test (melody, bass, drums, 8 bars); open, picture; bring the bass to the front, picture; choose Triangle; Silent; undo; Play and see the playhead move; without instruments, see the line (`STROBE_INSTRUMENTS=/nowhere`).
- Look at the picture beside `ui-mockup.html#midi`.

## Left out

Changing notes and parts (362), a keyboard one can play, showing the score, recording from a MIDI keyboard.

## When you are done

- Quick check while working: `cargo test -q` and `bin/hidden nsh test --target linux Music.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
