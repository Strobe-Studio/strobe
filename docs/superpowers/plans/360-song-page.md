# Song page engine: tuning, Studio.song and notes renderer
<!-- dangle: depends=973,069 -->

Carries out the engine side of the song page in `docs/design/music.md` and `docs/design/window.md`.

This is part 1 of the old plan 360. UI is 974; instrument menu/download is 975; changing notes is 362/976. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/songs/` (341–342, 968–972), `crates/strobe-core/src/editor.rs`, `crates/strobe-sound/src/speaker.rs`, `ext/strobe-native/src/stage.rs`, `src/studio.ts`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 320 (`tuning.rs`, `try_out`) is not landed in this chain.** Build the minimal pieces this page needs here, modeled on the existing speaker and scene editor code. Do not wait for 320 and do not build the sound page.

## Goal

Give the song page its engine: tuning of the file beside a `.mid` with undo, a summary for the window, a GPU note renderer with hit testing, and speaker preview calls.

## Files

- new `crates/strobe-core/src/tuning.rs`
- `crates/strobe-sound/src/speaker.rs` — minimal `try_out`/`retune`/`at`
- `ext/strobe-native/src/lib.rs`
- new `ext/strobe-native/src/notes.rs`
- `src/studio.ts`
- tests in `crates/strobe-core`, `crates/strobe-sound`, and `crates/strobe-native` / window where appropriate

## tuning.rs

`SongTuning` (from 340) with undo, for the file beside a `.mid` (`theme.mid.yaml`):

- Commands: `{"do":"set","volume":0.9}`, `{"do":"track","track":2,"plays":"bass-finger"}`; track fields `"volume"`, `"mute"`, `"name"`; `null` takes a field out.
- For a `.mid` the `.mid` bytes are the same after all of them. For a `.song.yaml`, volume/plays/mute changes go into the song file through the change commands of 971; there is no beside file.
- `open(command)`, `run`, `undo`, `redo`, stamp, and "changed outside" as for scenes (`crates/strobe-core/src/editor.rs`).
- Comments in the beside YAML stay, via `yaml.rs`.

## Studio.song and the notes renderer

`Studio.song(path)` gives once what the page needs: length, tempo and bars in short, and for each track `{ track, name, plays, label, volume, mute, notes: number }`. **The notes themselves are not sent to the window.**

They are drawn by a GPU renderer `strobe/notes` in `ext/strobe-native/src/notes.rs`, made like `stage.rs`, with the props `song`, `front` (the track), `from`, `scale` (seconds, points per second), `low`, `high` (keys), `at` (playhead) and `revision`. A file of 100,000 notes must scroll without a stutter.

`fn note_at(x, y) -> Hit` in `notes.rs` answers which note, and which part of it (body, end, strength), is under a point, and for a song file also its pattern and bar. The page uses it to show and play a note; 362 uses it to change one.

## Playing

- Add the minimal speaker calls to `speaker.rs`:
  ```rust
  pub fn try_out(take: Take);
  pub fn retune(take: Take);        // change to a new Take at the same place, 20 ms fade
  pub fn at() -> f64;               // current position in seconds
  ```
  Follow how 300 plays previews now. Use interior mutability/singleton state as `speaker.rs` already does.
- A changed track makes a new `Take` in the background; the old one plays on until it is ready, then it is changed over at the same place with a 20 ms fade.
- `from_tracks` of 340/965 gives the `Take` for "Only this one" / hearing one track.

## Tests

- `tuning.rs`: commands and undo for tracks; the `.mid` has the same bytes after all of them; comments stay; outside change reported.
- For a `.song.yaml`, tuning changes go through 971's commands and change the song file.
- `Studio.song` returns the right summary and does **not** include note lists.
- `note_at` at the body, the end, the strength line, between two notes, and where notes of two tracks lie on each other (the front one wins).
- 100,000 notes: one picture under 8 ms in a release build. Print it.
- Speaker `try_out`/`retune`/`at`: a retune changes over with a 20 ms fade and keeps the position.

## Left out

The page UI and shared top row (974), Plays as menu, real instrument groups and Get them download (975), changing notes/arranging (362, 976), sound page (305, 977), a keyboard to play, showing the score, recording from a MIDI keyboard.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core -p strobe-sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
