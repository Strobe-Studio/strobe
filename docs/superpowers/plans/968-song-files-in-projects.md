# Song files in projects, playback and the songs skill
<!-- dangle: depends=341 -->

This is part 2 of the old plan 341. Parsing, mistakes and `write_bar` are 341. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/sound-and-tables.md` ("Music"), `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/songs.rs`, `project.rs`, `check.rs`, `lib.rs`, the template's `AGENTS.md` and template skills. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A `.song.yaml` in `music/` plays wherever a `.mid` does in a project, `strobe check` reports every mistake with file and line, and the `songs` skill teaches the format.

## Files

- `crates/strobe-core/src/project.rs`, `check.rs`, `lib.rs`
- the template's new skill `songs` and its row in `AGENTS.md`
- copies in `examples/first-bounce`
- tests in `crates/strobe-core/tests/songs.rs` and `crates/strobe-cli` where project playback is tested

## In the project

- `Project::song(path)` gives `Song` and `SongTuning` for both kinds of file; `Takes` asks only that. `.song.yaml` has no file beside it: its own `volume`, `plays` and so on are the tuning.
- `.song.yaml` is allowed as `src` in `audio` of a scene and of a shot, in `sounds.music("theme")` and `sound("theme")` (536), and in `files()` under music.
- A name stands for `theme.song.yaml`, else `theme.mid`, else a recording; when two of them exist, `strobe check` says which one plays.
- `strobe check` gives every mistake of every song with file and line.
- A saved change is heard at the next Play, by the stamp, as for other sounds.

## The skill `songs`

At most 90 lines:

- the format from `music.md` with one complete example,
- the table of what is in a bar,
- "run `strobe check` after writing",
- six rules for music that works in a game:
  1. a loop ends so that its start follows;
  2. bass on the root when the chord changes;
  3. leave room, not every eighth filled;
  4. a melody has a shape that comes back changed;
  5. two instruments not in the same octave;
  6. quieter than the sounds of the game.

**A test reads each example in the skill and in `music.md`.**

## Tests

- `Project::song` works for `.song.yaml` and `.mid`; `.song.yaml` tuning comes from its own fields.
- `.song.yaml` is accepted in scene audio, shots, `sounds.music`, `sounds.sound` and `files()`.
- Name resolution: `.song.yaml` beats `.mid` beats recording; two names produce the `strobe check` message.
- `strobe check` reports every mistake with file and line; a valid project prints nothing.
- A saved change is heard at the next Play by the stamp.
- `strobe render` of a scene with a song has sound.
- The skill examples are read by the test; the template's `AGENTS.md` has the `songs` row; copies match.

## Left out

The command and changing songs (342, 971–972), choosing parts while a game runs (343, 973), the page (360, 362), `echo`, Strobe-made instruments, `@`, web games (355).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test songs`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
