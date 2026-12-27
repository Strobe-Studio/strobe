# Games with code as a program
<!-- dangle: depends=525,480 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/publish.md`.

## Goal

A published Windows, Mac or Linux program runs a game's TypeScript, in QuickJS, with mouse, touch and keys. After this every way of publishing can do the same.

Files: `crates/strobe-desktop/Cargo.toml`, `src/lib.rs`, `src/shell.rs`, new `src/input.rs`, `tests/play.rs`; `crates/strobe-publish/src/native.rs`; `crates/strobe-pack/src/lib.rs` (`KNOWN`).

## What changes

`Playing` (470) has two kinds inside: **Film**, as before, and **Game**, a `strobe_game::quick::Game` with `features = ["quick"]`. Which one is decided by the same function as in 525; move that rule to `strobe-game` (`pub fn needs_world(index, start: &Scene, …) -> bool`) so both use it.

- `Files` for the game reads from `strobe_pack::Reader`. Everything is there from the start, so nothing waits.
- `pass(seconds)`: full steps of `1/step`, at most a quarter of a second, the rest dropped.
- `put(input)` gathers what came in until the next step.
- `painter`: `Painter::living`.
- `Out`: sounds go to the `Speaker` (for `press` and frame actions already here; 535 adds the calls from code), links to the system's browser (`open = "5"`, MIT) and only `http`, `https` and `mailto`, console lines to stderr.
- Time limit for one call: 10 seconds, then that call is stopped and the game goes on.

## Input from winit (`src/input.rs`)

- `PhysicalKey::Code` to `Key`: a table. It is the same place on every keyboard, as `event.code` in browsers. `typed` from `KeyEvent::text`.
- Mouse as finger 0, touches as 1 and on; places through the fitted picture. A click made while the window was not in front only brings it to the front.
- Losing the focus lets all keys go.
- Space, arrows and Escape belong to the game now. Alt+Enter stays full screen; Escape leaves full screen **and** reaches the game.
- The pointer becomes a hand over what reacts, and hides in full screen only when the game has not used the mouse for 2 seconds.

`strobe-desktop` must not contain `swc`: the code in the pack is JavaScript already.

## The build

`quickjs-jit` compiles C, so `scripts/players.sh` and the workflow need a C compiler; GitHub's machines have one. For `x86_64-pc-windows-msvc` that is `cl.exe`; say in the workflow which target is built. Program size grows by about 1.5 MB.

## Tests

`tests/play.rs`, without a window:

- The game of 525's test, packed: put a press on the button, step, the scene is `level-1`; hold right, the ball moves.
- The places after 300 steps equal the file that 525's Rust test writes.
- An error is told once with `library/Ball.ts:12`, and the next step works.
- A file of the game is read only from the pack: a project folder beside it is not looked at.
- `Key`: every name in `game-code.md` has a `KeyCode`, and the browser's table in `game.js` knows the same names (read `game.js` as text and compare).

With a window, hidden: `strobe-player` gets a test option `--keys "right*60"` that holds keys for a number of steps before `--shot`; compare the picture with the one from the browser test's scene, by eye. Only through `scripts/hidden.sh`.

Publish to `linux` and run the result from another folder: the same.

## Left out

Gamepads, sounds from code (535), saving (545), phones, code protection, reading files from code.

## When you are done

- Quick check while working: `cargo test -q -p strobe-desktop -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `cargo test -q -p strobe-desktop && scripts/test.sh`
