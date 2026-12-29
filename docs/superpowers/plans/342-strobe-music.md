# strobe music look and musical hints
<!-- dangle: depends=968,967,068 -->

Carries out the look/read part of "strobe music" in `docs/design/music.md`.

This is part 1 of the old plan 342. Change/editor are 971; MIDI in/out are 972. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/settings.md` ("Adding a setting or a command"), `docs/design/command-line.md`, `crates/strobe-core/src/songs.rs` (341/968), `crates/strobe-cli/src/tools.rs` (067), `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

`350`/`967` made `strobe music [folder]`, the list with instruments. It stays as `strobe music list`, also without a word after it.

## Goal

An agent that cannot hear can see what a song is like: its form, patterns, notes and worked-out hints, as text, JSON or a picture.

## Files

- `crates/strobe-core/src/songs.rs` — split into `crates/strobe-core/src/songs/mod.rs` plus new `look.rs` (change.rs comes in 971, midi.rs in 972)
- `crates/strobe-cli/src/tools.rs` — add `look` to the tools list
- new `crates/strobe-cli/tests/music.rs`
- new `crates/strobe-core/tests/song_look.rs`

## Look

`strobe music look theme`, as text and with `--json`:

```
theme: 12 bars of 4/4 at 96, 30 seconds, A minor, goes back to calm
calm   bars 1-4    tune
fight  bars 5-12   tune +12, chords 50%, beat
tune   lead, square   A4 to E5   6 notes a bar at most, 40 % silent
  1  A4 1/4, C5, E5 1/2
chords keys, piano    Am | Am | F | E7
Look at: bar 5, lead and keys lie in the same octave. Bar 4 of tune: G# is outside A minor (it belongs to E7).
```

- The hints are worked out, never guessed:
  - notes outside the key that no chord of that moment holds;
  - two instruments within a third for more than two bars;
  - an instrument louder than all others together;
  - a loop whose last note is more than an octave from its first;
  - a bar with more than 16 notes of one instrument;
  - the same bar more than 8 times.
- Each hint has a test with a song that has it and one that has not.
- `--picture out.png` draws the notes as the page does, for agents that can see (a plain picture of our own here: time across, keys up, a color for each instrument).

## Tests

- Every command above, with `--json`, against kept text.
- Each of the six hints: a song that has it and one that does not.
- `--picture out.png` writes a picture; save its path for a person.
- Over MCP: `look` is in the tool list and works; the list matches its kept text.
- Help includes an example that runs; mistakes say what to do next.

## Left out

Change and undo (971), MIDI in and out (972), the page (360, 362), asking an agent for a song (364), sound files into notes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test music`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
