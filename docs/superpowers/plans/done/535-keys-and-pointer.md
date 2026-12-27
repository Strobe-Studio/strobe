# Keys and pointer in code
<!-- dangle: depends=522 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-game/src/input.rs` (505).

## Goal

`keys` and `pointer` of `game-code.md` work, in the Play tab and in tests.

Files: `crates/strobe-game/js/strobe.js`, `src/input.rs`, `src/host.rs`, new `tests/input.rs`; `ext/strobe-native/src/game.rs`, `src/play.tsx` (the wheel); `Play.test.tsx`.

## In code

All of it is the state **of this step**, set before anything else runs, so two clips that ask see the same.

| | |
|---|---|
| `keys.down("left")` | is held |
| `keys.hit("space")`, `keys.up("space")` | went down, or up, in this step. A key pressed and let go within one step counts as hit |
| `keys.typed` | the letters typed in this step |
| `pointer.x`, `.y`, `.down`, `.hit`, `.up`, `.here` | in the scene's coordinates; the mouse, or the first finger |
| `pointer.wheel` | turned in this step, in steps of about 1; a pinch does not count |
| `pointer.all` | `[{ id, x, y, down, hit, up }]` |

- An unknown name is an error with a hint: "There is no key arrowleft. Did you mean left?"
- A press on a button is also a `pointer.hit`. `pointer.on` is the clip that got it, or `null`, so that a game can ignore presses on buttons.
- While paused by `game.pause()`, `update` does not run, so nobody asks; what went down before must be pressed again to count as a hit.
- Everything comes through `Input` and the start of `step`; no clip asks Rust for it again. 537 adds `pads` in the same place.

## Tests

- In QuickJS: down, hit, up over steps; hit within one step; the order of two fingers; the wheel; the hints; `pointer.on`.
- Two runs with the same input are equal.
- In `Play.test.tsx`: a real key held moves the ball while it is down and not after; a press beside every button gives `pointer.x` and `y` within 1 unit, at two window sizes.

## Left out

Gamepads, browsers and programs (537), sounds (536), choosing buttons by key (507), text fields.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
