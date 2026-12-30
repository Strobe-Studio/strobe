# Frame actions from a .swf
<!-- dangle: depends=593 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/flash/` (584), and plans 505 and 585 in `done/` if needed. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 3 of the old plan 576. Sounds are 576. Texts are 593. Do not write them here.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or the report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Goal

Frames that acted on their own in an old `.swf` become sound calls or simple calls, and anything more complicated is noted for the maker instead of being guessed.

## Files

- `crates/strobe-cli/src/flash/clips.rs`
- new `crates/strobe-cli/tests/swf_actions.rs`

## What the importer does

- A frame whose actions are **only**:
  - `stop()`,
  - `play()`,
  - `gotoAndPlay` or `gotoAndStop` with a fixed label or number, or
  - one call without arguments (`knife()`, `_root.shoot()`),
  gets `calls` (505).
- Write them like `{"at":8,"call":"knife"}`. Several such actions in a row on one frame are several calls.
- Where 584 already made `hold` or `once` of a `stop()`, that stays and no call is written.
- If the frame has anything else in it, write only a note. The script is in `references/flash/scripts/` (585). Do not try to translate general ActionScript here.

## Tests

In `crates/strobe-cli/tests/swf_actions.rs`, build small `.swf` files in the test:

- A frame with `stop()` makes `hold`/`once` as 584 does, and no call.
- A frame with `knife()` makes `{"at":…,"call":"knife"}`.
- A frame with both `stop()` and `knife()`: the call is written when it is not covered by `hold`/`once`; otherwise only what 505 expects.
- A frame with `gotoAndPlay("label")` or a fixed frame number becomes a call.
- A frame with an `if` or any other action gets a note and no call.
- `strobe check` says nothing on the imported project.

## Left out

General ActionScript translation, scripts from older `.fla` files (585), buttons' words and hit areas, pictures, fonts, streamed sound (579).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_actions`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
