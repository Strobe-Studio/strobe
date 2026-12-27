# strobe play: gamepads, saved values, and a tool over MCP
<!-- dangle: depends=560 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-code/src/play.rs` (565).

## Goal

What 565 left out because gamepads (537), saved values (547) and the list of tools (700) were not there yet.

Files: `crates/strobe-code/src/play.rs`; `crates/strobe-cli/src/tools.rs`, `tests/play.rs`; the template's `check-your-work` and `game-code` skills.

## What is new

- `hold` takes `pad:a` for the first gamepad's button and `pad:left` for its stick, with `"to": [1, 0]`.
- `"saves": { "progress": { "level": 2 } }` in a script: what the game finds saved. Saves are in memory; what the game saved is in the answer as `saved`.
- Agents reach it over MCP: `play` in the list in `tools.rs`, with the script as its input and pictures as pictures.
- `check-your-work` gets the two sentences about `strobe check` and `strobe play --all` that `game-code` has.

## Tests

- A pad's button and its stick; a game that reads a saved value and saves another; no file is written.
- `play` over MCP with a picture; the list of tools against its kept text.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test play`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
