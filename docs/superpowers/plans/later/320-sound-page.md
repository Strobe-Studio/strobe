# The sound page
<!-- dangle: depends=310 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

> 360 (the song page) runs before this and may have made `tuning.rs`, `try_out`, `retune`, `at` and the page's top row already. Use them and add what is missing.

## Goal

A sound opens as a page to hear it, trim it and set how it plays, without changing the file. It carries out "The sound view" in `docs/design/sound-and-tables.md`. Picture: `ui-mockup.html#sound`.

Files: new `crates/strobe-core/src/tuning.rs`; `crates/strobe-sound/src/lib.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, new `src/sound.tsx`, `src/panes.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Sound.test.tsx`.

## The engine

`tuning.rs`: a small editor for the file beside a sound, in the style of `StyleBook` (245): `open`, `run`, undo and redo, the stamp, and writing at once.

| Command | Does |
|---|---|
| `{"do":"set","start":0.02,"end":0.58}` | Any of 300's fields; `null` is the default |
| `{"do":"reset"}` | Everything back; the file beside it goes |
| `{"do":"undo"}`, `{"do":"redo"}` | |

Changes of the same fields within one drag are one step: `{"do":"set",…,"done":false}` while dragging.

`Speaker` gets a second way to play, for one sound with a `Tuning` that can change while it plays:

```rust
pub fn try_out(&mut self, take: Arc<Take>, tuning: Tuning, from: f64, repeat: bool);
pub fn retune(&mut self, tuning: Tuning);       // heard at once, without a click
pub fn at(&self) -> Option<f64>;                // seconds of the file
```

Starting a scene ends it, and the other way round.

`strobe-native`: `Studio.sound(path)` opens and gives `{ seconds, rate, channels, tuning }`; `Studio.runSound(path, command)`; `Studio.hear(path, from, repeat)`, `Studio.quiet()`, `Studio.heard()` for the playhead. (`Studio.sound(frame)` exists for scenes; keep that and choose clear names beside it.) A file that cannot be read: "voice.m4a could not be read. Strobe plays MP3, OGG, FLAC and WAV." with the old "Open in another app" button.

## The page: src/sound.tsx

As in the mockup, from top to bottom on `bg-sidebar`:

- **A row:** a round Play button of 44 points in yellow, a loop button, then "0.21 s of 0.56 s" in figures of equal width; at the right **Record** (330 adds it; leave it out here) and **Replace**.
- **The wave:** green `#22c55e`, as tall as the page gives, at most 320 points, in a rounded dark box. What is trimmed away is the same wave at 25 %. Drawn on a `Canvas` from `Studio.wave` with one column per pixel of the screen. A thin line in the middle.
- **Trim:** two white flags of 2 points with a grip at the top. Drag them; the time shows beside the flag while dragging. They cannot cross; 0.01 seconds stay.
- **Fades:** a small round grip at the top of each flag. Pull it inwards; the fade is a dark curved edge over the wave.
- **Playhead:** 2 points, yellow. Press the wave to put it there; drag to select nothing, just move it.
- **Under it** a thin row of times.
- Wheel with Ctrl zooms in time around the pointer, wheel alone moves, "Fit" as a small button at the bottom right when zoomed.
- When a side of the wave is quiet at its start or end (below -50 dB for over 0.05 s), the words "Cut the silence" appear as a button under the wave. It sets `start` and `end`.

Keys: Space plays and stops. It starts from the playhead, or from the first flag when that is outside. Loop repeats the trimmed part. `[` and `]` put the start and the end at the playhead. Ctrl+Z is for this sound. When the page loses its tab or another page comes in front, it stops.

## The right panel

**Sound:** Volume (in %, 0 to 400), Fade in, Fade out (seconds, two decimals), Pitch ("-2 half steps", with one decimal), Varies by (%), Length ("0.56 s of 0.70 s", not editable), and "Back to the original", only when something is set. All as scrub numbers; dragging one while it plays is heard at once.

**Used in:** the scenes and boards with this sound (`Shelf::users`, 100), each a press away. For `vary` over 0, a line in grey: "Each time it plays it sounds a little different. Press Play a few times."

**Replace** opens the file picker, copies the chosen sound over this one's place and keeps its name and settings. When the ending differs, the new file gets the new ending, every use is changed with it, and the old one goes. Before that it asks once: "Replace bounce.wav everywhere? The old file goes to the trash." Use the `trash` crate as `delete_item` (100) does.

## Tests

- `tuning.rs`: every command, one drag is one undo, an outside change wins and is told.
- `Speaker` with the mock output: `retune` during play changes the loudness without a jump over 0.02 between two samples.
- Replace: same ending; another ending with two scenes and a board that use it.
- Window (`Sound.test.tsx`, muted as always): open `audio/bounce.wav`, picture; drag the right flag, see the length change; pull a fade, picture; Volume 50 %; Undo three times, and the file beside it is gone; Play and see the playhead move; "Cut the silence" on a sound with silence at its start.
- `examples/first-bounce` does not change: the tests work on a copy.

## Left out

Recording (330), cutting pieces out of the middle, effects, joining sounds, a picture of the tones.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core -p strobe-sound` and `bin/hidden nsh test --target linux Sound.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
