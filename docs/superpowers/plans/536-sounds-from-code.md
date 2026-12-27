# Sounds from code, heard in the Play tab
<!-- dangle: depends=300 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md`, `crates/strobe-sound/src` (300).

## Goal

`clip.sound()` and `sounds` of `game-code.md` work: code and frames ask for a sound, and it is heard in the Play tab.

Files: `crates/strobe-game/js/strobe.js`, `src/host.rs`, `src/quick.rs`, new `tests/sounds.rs`; `crates/strobe-sound/src/lib.rs`; `ext/strobe-native/src/game.rs`; `src/play.tsx` (one button); `crates/strobe-code/src/play.rs` (writes them down); the template's `game-code` skill.

## In code

```ts
const s = this.sound("bounce", { volume: 0.8, pan: -0.3, speed: 1.2, loop: true });
s.stop(0.2); s.volume = 0.5; s.playing;
sounds.music("theme", { fade: 1, loop: true });   // the piece that plays now fades out
sounds.music(null, { fade: 2 });
sounds.volume = 0.5; sounds.musicVolume = 0.7; sounds.stop();
```

- A name is a file in `audio/` or `music/` without its ending, with folders if any: `"steps/gravel-1"`. Unknown: an error with the nearest name.
- **What was set beside the file** (`bounce.wav.json`, 300) holds here too. `vary` takes its chance from a **second** seeded source, so that sound does not change the game's own random numbers.
- A clip's sound ends when the clip goes, if it loops; a short one plays to its end. `pan` left out: the middle. `pan: "place"`: worked out from where the clip is on the stage, once at the start.
- At most 32 at once, and at most 4 of the same file begun within 50 ms: the oldest of them ends.
- Sounds asked for in a step begin at its end, in order. `volume` of a sound can be moved with `to` (522).
- `sound` on a frame or a button (505) goes the same way.
- The library sends `{ do: "sound", … }`; Rust gives back a number; the player at hand does the rest. In a run without a screen (565) they are only written down, with the step they began in.

**The speaker:** `strobe-sound` gets `start_one(&mut self, take: Arc<Take>, how: How) -> u64`, `change(u64, …)`, `end(u64, fade)`: a `Voice` more in the sound that owns the `Mix`. All through `Voice` and `Tuning`; no second way to play. Files are read before they are needed: when a scene opens, every name that stands as plain text in the code or in `calls`. One that is not ready is left out, with a line in the console.

**In the tab:** a button Sound on and off beside One step. Pausing the game pauses its sounds; ending it ends them.

## Tests

- Sounds as a list of what was asked, with steps: a ball that bounces three times; the limits; a loop that ends with its clip; music that changes; a frame call.
- Two runs with `vary` have the same sounds and the same random numbers as a run where sound is off.
- In the tab with `STROBE_MUTE=1`: a loop starts and stops; count the speaker's voices. None is left after the tab is closed.
- Nobody listened: say so.

## Left out

Browsers and programs (537), `.mid` files, `strobe check` for sound names (537), effects.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick && cargo test -q -p strobe-sound`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
