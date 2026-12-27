# Keys, pointer, gamepads and sounds from code
<!-- dangle: depends=530 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md`.

## Goal

`keys`, `pointer`, `pads`, `sounds` and `clip.sound()` of `game-code.md` work in browsers and in programs.

Files: `crates/strobe-game/js/strobe.js`, `src/input.rs`, `src/host.rs`, new `tests/input.rs`; `crates/strobe-code/types/strobe.d.ts`; `crates/strobe-web/js/game.js`, `js/sound.js`; `crates/strobe-desktop/src/input.rs`, `Cargo.toml`; `crates/strobe-sound/src/lib.rs`; the template's `game-code` skill.

## Input in code

All of it is the state **of this step**, set before anything else runs, so two clips that ask see the same.

| | |
|---|---|
| `keys.down("left")` | is held |
| `keys.hit("space")`, `keys.up("space")` | went down, or up, in this step. A key pressed and let go within one step counts as hit |
| `keys.typed` | the letters typed in this step |
| `pointer.x`, `.y`, `.down`, `.hit`, `.up`, `.here` | in the scene's coordinates; the mouse, or the first finger |
| `pointer.wheel` | turned in this step, in steps of about 1; a pinch does not count |
| `pointer.all` | `[{ id, x, y, down, hit, up }]` |
| `pads` | a list of four, `undefined` where there is none |
| `pads[0]?.down("a")`, `.hit("start")`, `.left.x`, `.left.y`, `.right`, `.name` | -1 to 1, y downwards, 0 within 0.15 of the middle |

- An unknown name is an error with a hint: "There is no key arrowleft. Did you mean left?" In TypeScript `KeyName` is a union.
- Keys that `World` used up for choosing buttons (`World::uses`, 505) are not told.
- A press on a button is also a `pointer.hit`. `pointer.on` is the clip that got it, or `null`, so that a game can ignore taps on buttons.
- While paused by `game.pause()`, `update` does not run, so nobody asks; what went down before must be pressed again to count as a hit.

**Gamepads.** Browser: `navigator.getGamepads()` once for each step, buttons by the "standard" layout; others are ignored with one console line. An iframe needs `allow="gamepad"`; the line from 440 has it. Programs: `gilrs = "0.11"` (Apache-2.0 or MIT). On Linux it links `libudev`, which every desktop has; check with `ldd` and say so. Only the start of a press counts as a tap for unlocking sound, and in browsers a gamepad does not count at all: the first scene still needs one tap or key.

## Sounds

```ts
const s = this.sound("bounce", { volume: 0.8, pan: -0.3, speed: 1.2, loop: true });
s.stop(0.2); s.volume = 0.5; s.playing;
sounds.music("theme", { fade: 1, loop: true });   // the piece that plays now fades out
sounds.music(null, { fade: 2 });
sounds.volume = 0.5; sounds.musicVolume = 0.7; sounds.stop();
```

- A name is a file in `audio/` or `music/` without its ending, with folders if any: `"steps/gravel-1"`. Unknown: an error with the nearest name. `strobe check` finds names written as plain text in `sound("…")` and `music("…")`; in `project.d.ts` they are the union `SoundName`.
- **What was set beside the file** (`bounce.wav.json`: start, end, fades, volume, pitch, `vary`) holds here too, as everywhere. `vary` takes its chance from a **second** seeded source, so that sound does not change the game's own random numbers.
- A clip's sound ends when the clip goes, if it loops; a short one plays to its end. `pan` left out: the middle. A game may give `pan: "place"`: worked out from where the clip is on the stage, once at the start.
- At most 32 at once, and at most 4 of the same file begun within 50 ms: the oldest of them ends. It is quieter for the ears and the computer.
- Sounds asked for in a step begin at its end, in order.
- The library sends `{ do: "sound", … }`; Rust gives back a number; the player at hand does the rest. In a run without a screen they are only written down, with the step they began in.
- All of them go through `Voice` and `Tuning` of plan 300, or in browsers through the same numbers. Browser: `AudioBufferSourceNode` with `playbackRate`, `GainNode`, `StereoPannerNode`. Music longer than 20 seconds: decode ahead is fine; let the last piece go. Before the first tap: a loop is remembered and starts when sound is unlocked, a short one is dropped.
- Programs: `strobe-sound` gets `start_one(&mut self, take: Arc<Take>, how: How) -> u64`, `change(u64, …)`, `end(u64, fade)`: a `Voice` more in the sound that owns the `Mix`. If the sound page (320) made such calls, use them.
- `.mid` files play like the others. In programs a song is worked out before it is needed: begin when its scene opens, for every name written as plain text in the code. In browsers 355's `Song` plays it a little at a time and needs no such start; if 355 has not landed, 450's message appears and the rest plays.

## Tests

- `tests/input.rs` in QuickJS: down, hit, up over steps; hit within one step; a dead zone; the order of two fingers; a used-up arrow key in a menu; the hints.
- Sounds as a list of what was asked, with steps: a ball that bounces three times; the limits; a loop that ends with its clip; music that changes.
- Two runs with `vary` have the same sounds and the same random numbers as a run where sound is off.
- `tests/game.mjs`: a real key held; `navigator.getGamepads` replaced by a made-up pad; a sound's node has the asked rate and pan.
- Programs: `--keys` of 527; a loop starts and stops (count the speaker's voices with `STROBE_MUTE=1`).
- The `.d.ts` test of 530 covers the new names.
- Nobody tried a real gamepad or listened: say so.

## Left out

Shaking gamepads, recording, effects, changing which key does what (a game can do it), text fields.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
