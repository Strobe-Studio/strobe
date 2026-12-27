# Gamepads; keys and sounds in browsers and programs
<!-- dangle: depends=530 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also plans 535 and 536 (perhaps in `done/`), `docs/design/sound-and-tables.md`.

## Goal

`pads` works everywhere, and `keys`, `pointer` and sounds from code, which the Play tab has since 535 and 536, work in browsers and in programs too.

Files: `crates/strobe-game/js/strobe.js`, `src/input.rs`, `tests/input.rs`; `crates/strobe-code/types/strobe.d.ts`; `crates/strobe-web/js/game.js`, `js/sound.js`; `crates/strobe-desktop/src/input.rs`, `Cargo.toml`; `ext/strobe-native/src/game.rs`; `crates/strobe-core/src/check.rs`.

## Gamepads

| | |
|---|---|
| `pads` | a list of four, `undefined` where there is none |
| `pads[0]?.down("a")`, `.hit("start")`, `.left.x`, `.left.y`, `.right`, `.name` | -1 to 1, y downwards, 0 within 0.15 of the middle |

Browser: `navigator.getGamepads()` once for each step, buttons by the "standard" layout; others are ignored with one console line. An iframe needs `allow="gamepad"`; the line from 440 has it. Programs: `gilrs = "0.11"` (Apache-2.0 or MIT). On Linux it links `libudev`, which every desktop has; check with `ldd` and say so. Only the start of a press counts as a tap for unlocking sound, and in browsers a gamepad does not count at all: the first scene still needs one tap or key. The Play tab reads them with `gilrs` too.

In TypeScript `KeyName` and the names of buttons are unions. Keys that `World` used up for choosing buttons (`World::uses`, 507) are not told.

## Sounds elsewhere

- Browser, by the same numbers as `Voice`: `AudioBufferSourceNode` with `playbackRate`, `GainNode`, `StereoPannerNode`. Music longer than 20 seconds: decode ahead is fine; let the last piece go. Before the first tap: a loop is remembered and starts when sound is unlocked, a short one is dropped.
- Programs: the speaker's `start_one`, `change` and `end` of 536.
- Songs (`.mid`, and `.song.yaml` with the parts of 343) play like the others. In programs and in the Play tab a song is worked out when its scene opens, for every name written as plain text in the code. In browsers 355's `Song` plays it a little at a time; if 355 has not landed, 450's message appears and the rest plays.
- `strobe check` finds names written as plain text in `sound("…")` and `music("…")`; in `project.d.ts` they are the union `SoundName`.

## Tests

- In QuickJS: a dead zone; a used-up arrow key in a menu.
- `tests/game.mjs`: a real key held; `navigator.getGamepads` replaced by a made-up pad; a sound's node has the asked rate and pan.
- Programs: `--keys` of 527; a loop starts and stops (count the speaker's voices with `STROBE_MUTE=1`).
- The `.d.ts` test of 530 covers the new names.
- Nobody tried a real gamepad or listened: say so.

## Left out

Shaking gamepads, recording, effects, changing which key does what.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
