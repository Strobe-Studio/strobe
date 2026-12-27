# Event and timeline sounds, repeats, and sounds in the timeline
<!-- dangle: depends=296 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A sound in a scene can play on its own from a frame, or follow the timeline, repeat, and have a volume; and people can put it there in the window. It carries out "In a scene" in `docs/design/sound-and-tables.md`.

Files: `crates/strobe-player/src/format.rs`; `crates/strobe-sound/src/mix.rs`; `crates/strobe-core/src/editor.rs`; `ext/strobe-native/src/stage.rs`; `src/studio.ts`, `src/timeline.tsx`, `src/properties.tsx`, `src/finder.tsx` (only if it lists what can be dropped); new `Sounds.test.tsx`; the template's `scenes` skill.

## The format

```json
"audio": [
{"src":"audio/theme.ogg","at":1,"volume":0.5,"repeat":0},
{"src":"audio/steps.wav","at":20,"until":80,"repeat":0},
{"src":"audio/bounce.wav","at":13,"sync":"event"}]
```

| Field | Left out | Meaning |
|---|---|---|
| `sync` | follows the timeline | `event`: starts at its frame and then plays by itself |
| `repeat` | 1 | How many times. 0: until something stops it. At most 1,000. |
| `volume` | 1 | 0 to 4, multiplied with the sound's own (300) |
| `until` | its end | The frame on which it is stopped, after `at`. With a fade of 20 ms, so it does not click. |

`skip` stays. Fields are written only when used, in the order `src at skip until sync repeat volume`. `VERSION` stays 1; old files save the same. The same `src` may stand there several times.

## What the two kinds do

| | Follows the timeline | Event |
|---|---|---|
| Play from the middle | Starts at the right place in its middle | Only heard when the playhead **reaches** its frame, or play starts on it |
| The scene repeats | Starts again with it | A copy that still sounds goes on, and a new one starts. At most 8 at once of one entry; then the oldest ends. |
| The scene stops | Stops | In the editor: Stop ends it. In a game: goes on. |
| Rendered video | To the end of the video | The same |
| Slow pictures | The picture skips frames, the sound never waits | The same |

A looping sound in the timeline kind repeats its trimmed part without a gap: the fades are heard only at the very start and the very end.

**In `Mix`:** the number of frames that have passed since playing began decides, not the frame alone, since the scene repeats. `Mix::new` gets `repeats: bool` (true in the editor and on the web, false when rendering). For each time through, add the voices that start in it. Work out the start of each in samples from the count of frames, never by adding up. The stage and the speaker already start together; keep that.

The editor's `Repeat` and rendering must give the same first time through. A test compares them sample by sample.

## Commands

| Command | Does |
|---|---|
| `{"do":"add_sound","src":"audio/bounce.wav","at":13}` | `at` left out: the current frame. A sound of up to 2 seconds becomes `event`, a longer one follows the timeline. |
| `{"do":"set_sound","index":0,"sync":"event","repeat":0,"volume":0.5,"until":80,"at":12,"skip":0}` | Any of them. `null` takes one out. |
| `{"do":"remove_sound","index":0}` | |

If the editor has commands like these already, extend those. Give each new command its line in `EXAMPLES` of `editor.rs` (067); a test there asks for it. `look` (067) shows sounds as they are then: "Sound: audio/bounce.wav at 12, event". Each is one undo step. `state().audio` gets `[{index, src, at, last, sync, repeat, volume, until, skip}]`, where `last` is the frame on which it ends (with settings and repeats), or `length`.

## The timeline

Below the layers, one row for each entry, 22 points high, after a thin gap. At its left a small speaker icon and the name without folder and ending.

- A sound that follows: a bar from `at` to `last`, `#22c55e` at 25 %, with its wave in full green. Drag it to move `at`; drag its right end for `until`; its left end for `skip`.
- An event: a round dot at its frame, and its wave behind it, dimmed and without an end to pull.
- Where it repeats, a thin line at each start.
- Press to choose; Delete removes; double click opens the sound's page. Right click: Event or Follows the timeline, Repeat until stopped, Remove.

The wave comes from `Studio.wave(src, from, to, columns)`: the loudest and quietest sample per column, worked out in the background and kept. `take.rs` gets `pub fn wave(&self, from: f64, to: f64, columns: usize) -> Vec<[f32; 2]>`.

**Dropping a sound** from Files on the stage or the timeline adds it, on the stage at the current frame, on the timeline at the frame under the pointer.

## Properties

With a sound chosen in the timeline, the section **Sound here** as in the mockup's "In a scene":

- **Sync:** "Event: plays on its own" or "Follows the timeline".
- **Repeat:** "Once", "Until stopped", or "Times" with a number.
- **Volume:** a scrub number in %.
- **From frame**, **To frame**.
- A button "Open the sound" for trim, fades and pitch, with the quiet words "Changes it everywhere."

## Tests

- Round trip; `"sync":"stream"` and `"until"` before `"at"` are errors with their remedy.
- `Mix`: every cell of the table above, with takes of a rising row of samples; 8 copies at most; the loop without a gap; `until` with its short fade.
- 10,000 frames at 24 a second against 44,100 Hz: the last start is right within 1 sample.
- Rendering twice gives the same bytes.
- Window (`Sounds.test.tsx`): drop `bounce.wav` on the timeline, picture; drag it, undo; change to Event, picture; choose it and see Properties.
- Ask for the wave of a long file at 2,000 columns: under 50 ms the second time.

## The guide for agents

In the `scenes` skill, a part "Sound": the example, the table of fields, and "a sound that something causes is an event; music, voices and anything that lips or steps follow is not".

## Left out

Sounds inside clips, a volume that changes along the timeline, panning, moving through sound by dragging the playhead, MIDI (340).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `scripts/hidden.sh nsh test --target linux Sounds.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
