# Change the notes of a MIDI file

<!-- dangle: depends=790 -->

> **Find out first:** read ten MIDI files from different programs, write each back unchanged with `midly`, and compare the events. The crate is good but quiet (last release 2023). If something is lost, fix it on our side before you build the editor. Use free files from the web for this and do not add them to the repository.

Carries out "Music: the note editor" of `docs/design/directed-animation.md`. Picture: `docs/design/ui-mockup.html#midi`.

**Goal:** a `.mid` that opens in the music view can be written: add, move, stretch and remove notes, with undo, and hear it.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/directed-animation.md`, `docs/design/sound-and-tables.md` ("Music"), plans 340 and 360, and their code: `Song` in `crates/strobe-sound/src/song.rs`, the page `src/music.tsx`, the drawing `ext/strobe-native/src/notes.rs` with `note_at`. That view already draws notes, tracks, bars and strength, plays the file, and has one function that turns a point into a note. **Build on it; do not write a second one.**

## Files

new `crates/strobe-core/src/music.rs` (the editor of a song) and `tests/music.rs`; `crates/strobe-core/src/tuning.rs`; `ext/strobe-native/src/lib.rs` and `notes.rs`; `src/music.tsx`, `src/studio.ts`, `src/commands.ts`; `crates/strobe-cli/src/tools.rs`; `Music.test.tsx`; the template's skill for sound.

## Keeping the file

`Song` holds only what is needed for playing, and it ships in games, so do not make it larger. `SongFile` in `music.rs` keeps **every** event of the file in its order, remembers for each note its two events, and gives a new `Song` after each change. An untouched file is written back byte for byte: keep the first bytes and write those when nothing was changed. After a change:

- Format (0 or 1), ticks per beat, names, tempo, time signatures, programs, controllers, bends, texts and unknown events stay.
- A note is a start and an end event. Moving it moves both. Events at the same tick keep their order, ends before starts.
- A note without an end lasts to the end of its track, and gets one when saved.
- Two notes of the same pitch that overlap in one channel cannot be told apart in a file: the earlier is shortened to where the later begins.

## Commands (`run_music`, JSON, with undo; one drag is one step)

| Command | Does |
|---|---|
| `{"do":"add","track":1,"at":960,"pitch":64,"long":240,"strength":90}` | in ticks |
| `{"do":"select","ids":[…]}`, `{"do":"select_box","from":[t,p],"to":[t,p]}` | ids live as long as the file is open |
| `{"do":"move","by":[ticks, pitches]}`, `{"do":"stretch","by":120,"side":"end"}` | |
| `{"do":"strength","to":100}` or `"by"` | 1 to 127 |
| `{"do":"delete"}`, `copy`, `cut`, `{"do":"paste","at":1920}`, `double` | |
| `{"do":"to_grid","grid":"1/16","part":1}` | `part` 0.5 moves half way |
| `{"do":"transpose","by":-12}` | |
| `{"do":"tempo","at":0,"bpm":128}`, `{"do":"beats","at":0,"count":3,"of":4}` | |
| `add_track`, `remove_track`, `name_track` | a file of format 0 becomes 1 with the second track |
| `{"do":"length","bars":16}` | the end of the piece, for loops |

What a track plays as, its volume and mute stay in `<name>.mid.json`, as the sound plans have it (`SongTuning`, commands `set` and `track` of 360). Both share one undo list on the page: the last thing done is the first undone, whichever file it was in. Adding or removing a track moves the numbers in that file along.

## The view

- **Tools:** Select (V) and Pencil (B). With the pencil a press adds a note as long as the last one, a drag makes it longer; on a note it removes it. With select: a press picks, a drag moves, the last 6 points of a note stretch it, a drag on empty ground makes a box, Shift adds.
- **Grid** as a menu: 1/4, 1/8, 1/16, 1/32, with 3 instead of 2, Off. Alt lets go of it for the moment.
- Moving a note up or down plays it shortly, with the track's sound, at most 12 a second.
- **Strength** at the bottom, 64 high: a line with a dot for each note; dragging across several draws a line through all of them.
- Notes of other tracks are dim and cannot be pressed; a press on the track's name brings it to the front. Drum tracks (channel 10) show names of drums at the left in place of keys.
- Arrows move the selection by one grid step or one pitch, with Shift by a bar or an octave. Space plays from the line. Ctrl+D doubles the selection right behind itself.
- **Loop:** drag in the bar numbers to mark a stretch.
- New song (File, New): 4 bars, 120, one track, square.

Changes are heard without a stop: playing goes on, and the new notes count from the next tenth of a second.

**For agents:** `strobe music look <file>`: tempo, bars, tracks with range and number of notes, and the notes by bar as names (`1: E4 1/8, G4 1/8, - 1/4`); `strobe music change <file> '{…}'` with the commands above. So "a melody like this, but sadder" works in both directions.

## Tests

1. The files of the first step: unchanged gives the same bytes; one note moved changes only that.
2. Each command and its undo; 1,000 random commands, then undo all: the first song.
3. Overlapping notes of one pitch; a note without an end; format 0 with a new track.
4. Play the changed song to a wave: the moved note sounds at its new time (the energy at its frequency).
5. `Music.test.tsx`: draw four notes, move one, save, read the file. Pictures at both sizes with `scripts/hidden.sh`.
6. A file with 20,000 notes: dragging a note stays above 50 pictures a second.

## Left out

Recording from a keyboard, controllers as curves, scores with real notation, humming to notes, effects.

Done when: `scripts/test.sh`
