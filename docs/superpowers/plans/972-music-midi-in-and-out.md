# strobe music: MIDI in and out
<!-- dangle: depends=971 -->

This is part 3 of the old plan 342. Look is 342; change/editor are 971. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/sound-and-tables.md` ("Music"), `docs/design/command-line.md`, `crates/strobe-core/src/songs/mod.rs`, `change.rs`, `crates/strobe-cli/src/tools.rs`, `crates/strobe-sound/src/song.rs`, `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Bring a `.mid` into a `.song.yaml` that plays the same notes, and take a song out as `.mid` or `.wav`.

## Files

- new `crates/strobe-core/src/songs/midi.rs`
- `crates/strobe-core/src/songs/mod.rs`, `change.rs` if needed
- `crates/strobe-cli/src/tools.rs`
- `crates/strobe-cli/tests/music.rs` — extend
- `crates/strobe-core/tests/song_changes.rs` or new `tests/song_midi.rs`

## MIDI in

`strobe music from theme.mid` writes `theme.song.yaml` and leaves the `.mid` alone.

- Finds the grid (whole note through 48, or 32) that moves the notes least; says how many moved and by how much at most.
- Equal bars become one entry; stretches of bars that come again become one pattern.
- Chords that have a name get it only when they have the same notes.
- Names of tracks become instruments.
- What a song file cannot say (bends, pedal, a tempo that slides) is told in one line each.
- **An answer that must hold:** played, the new file has the same notes as the old at the same places, except for what it said.

## MIDI and WAV out

`strobe music out theme --to theme.mid` or `.wav`, `--part fight`, `--rounds 2`.

- The `.mid` has names, instruments as General MIDI programs, tempo and parts as markers.
- `--part` and `--rounds` choose what is rendered.

## Tests

- MIDI there and back for the example, for one with thirds, and for one played freely (random shifts up to 20 ms).
- `from` leaves the `.mid` unchanged; reports grid, moved notes and unsupported lines; invariant on notes at same places holds except reported.
- `out` to `.mid` has names, programs, tempo and markers; to `.wav` has audio and honours `--part` and `--rounds`.
- Over MCP: `from` and `out` exist; tool list matches kept text.
- Help examples run; mistakes say what to do next.

## Left out

The page (360, 362), asking an agent for a song (364), sound files into notes, browsers (355).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test song_midi` (or `song_changes`) and `cargo test -q -p strobe-cli --test music`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
