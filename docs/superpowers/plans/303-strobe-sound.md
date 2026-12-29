# strobe sound: look and make
<!-- dangle: depends=962,068 -->

Carries out the shell and MCP part of layered sounds.

This is part 1 of the old plan 303. Change/editor/MCP change are 963; sound style docs/skills are 964. Do not write them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `docs/design/command-line.md`, `docs/design/settings.md` ("Adding a setting or a command"), `crates/strobe-core/src/layered.rs` (302/962), `crates/strobe-cli/src/tools.rs` (067), `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

An agent that cannot hear finds out what a layered sound is like, and can render a test WAV from it, in the shell and over MCP.

## Files

- `crates/strobe-core/src/layered.rs` — split into `crates/strobe-core/src/layered/mod.rs` plus new `look.rs` if it grows
- `crates/strobe-cli/src/tools.rs` — add the commands to the tools list (067), so MCP has them too
- new `crates/strobe-cli/tests/sound.rs`

## Look

`strobe sound look rifle`, also `--json`:

```
rifle: 0.98 seconds, 5 layers, 6 versions, loudest -3 dB, in a street, 12 m away
crack  0.00-0.13  -9 dB   low 2 %  middle 31 %  high 67 %   locked
body   0.01-0.43  -5 dB   low 38 % middle 49 %  high 13 %   3 takes
thump  0.00-0.25  -7 dB   low 99 %                           sine 120 to 45
Look at: bolt is 24 dB quieter than body and may not be heard.
```

- Loudness is the loudest 50 ms. Low is under 200 Hz, high over 2,000.
- Hints are worked out, never guessed, each with a test: a layer over 20 dB under the loudest; the bend at work for more than 10 ms; over 0.05 s of silence before the first sound; two layers whose first peaks lie 5 to 30 ms apart (heard as a double hit); a single take in a sound that code plays.
- `--picture out.png` draws the layers under each other.

`strobe sound make rifle --to out.wav --times 10 --every 0.4` writes what ten in a row sound like.

## Tests

In `crates/strobe-cli/tests/sound.rs`:

- `look` against kept text and `--json`.
- Each hint with a sound that has it and one that has not.
- `--picture out.png` creates a picture; save its path for a person.
- `make --times 10 --every 0.4` creates a WAV of the right length; changing a number changes the output.
- Over MCP: `look` and `make` exist; the list of tools matches its kept text.
- Help text for both commands includes examples that run; mistakes say what to do next.

## Left out

Change/editor (963), sound style and skills (964), the page (305), asking AI for a layer (306), checking a project against its sound style.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
