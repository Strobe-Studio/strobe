# Sounds from a .swf
<!-- dangle: depends=547,536 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/flash/` (plans 584, 577, 578), and plans 505 and 536 in `done/` if needed. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 1 of the old plan 576. Texts are 593. Frame actions are 594. Do not write them here.

## Goal

Importing a game (584) also brings its sounds: each `DefineSound` is copied into the project and each `StartSound` on a frame becomes a sound call in that clip.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or the report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Files

- new `crates/strobe-cli/src/flash/media.rs`
- `crates/strobe-cli/src/flash/clips.rs`
- `crates/strobe-cli/src/flash/library.rs`
- new `crates/strobe-cli/tests/swf_sounds.rs`

## What the importer does

- `DefineSound` by name into `audio/`; a sound over 20 seconds into `music/`. MP3 as it is; raw and ADPCM as WAV.
- A sound with no name is called `sound-12` (the 12 is its character id).
- `library.csv` lists each imported sound with kind `sound`.
- `StartSound` on a frame becomes `calls` with `sound` (plan 505) in that clip. Volume and repeats that differ from "once, as loud as it is" get a note.
- Keep the rest of the importer's behaviour unchanged. Notes use the existing importer note format.

## Tests

In `crates/strobe-cli/tests/swf_sounds.rs`, build small `.swf` files in the test:

- A raw, an ADPCM and an MP3 sound. Each is decoded again and compared with the original sound.
- A sound over 20 seconds goes into `music/`; a shorter one goes into `audio/`.
- A name that is there is used; a name that is not there becomes `sound-12`.
- `library.csv` lists the sound with the kind `sound`.
- A `StartSound` on a frame writes `calls` with `sound`; a different volume or repeat count adds the note.
- `strobe check` says nothing on an imported project.

By hand, if a real `.swf` is at hand: compare sound lengths. Do not claim to have listened; say so in the report.

## Left out

Texts (593), frame actions (594), buttons' words and hit areas, pictures, fonts, streamed sound beyond what this importer does today (579).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_sounds`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
