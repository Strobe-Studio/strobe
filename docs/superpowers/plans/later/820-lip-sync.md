# Lip sync that can be corrected

<!-- dangle: depends=800 -->

> **Find out first:** run Rhubarb Lip Sync (MIT, a program of its own) on three recordings: clear English, mumbled English, another language with its `phonetic` mode. Render a mouth over each and watch it. Write down which are good enough to start from. If none is, build everything here but the call to it: setting mouths by hand from the wave is worth having alone.

Carries out "Lip sync" of `docs/design/directed-animation.md`.

**Goal:** from a voice recording and a mouth clip, keys that show the right mouth at the right time; any of them can be changed by hand and stays changed.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/directed-animation.md`, `.agents/skills/scene-format/SKILL.md`, plan 050's code (`kind: "clip"`, `play: "hold"`, `first`, labels), `crates/strobe-core/src/slots.rs` (`lipsync`), `src/timeline.tsx`.

## Files

New `crates/strobe-core/src/lipsync.rs`, `tests/lipsync.rs`; `editor.rs` (three commands); `format.rs` (one field); `crates/strobe-cli/src/tools.rs`; `examples/first-bounce/library/Mouth.clip.json`; `src/timeline.tsx`, `src/properties.tsx`, `src/commands.ts`; `LipSync.test.tsx`; the template's `scenes` skill.

## A mouth

A clip with labels `A` to `F` and, if wanted, `G`, `H`, `X`, one frame each. Missing ones: `G` is `B`, `H` is `C`, `X` is `A`. Any clip with labels `A` to `F` counts as a mouth. Draw one for the example: nine plain shapes in its style, 120 by 80, readable at 40.

## What it writes

Nothing new is drawn: the mouth is an instance with `play: "hold"`, and each change of shape is a key of its layer whose `first` is the frame of that label.

```json
{"at": 14, "shapes": [{"id":"mouth","kind":"clip","src":"library/Mouth.clip.json","x":610,"y":300,"w":60,"h":40,"play":"hold","first":4}]}
```

The mouth has to follow the head. So the instance normally lives **inside the head's clip or group**, and the keys are there. When the instance is in a clip, the clip's own timeline must run with the scene (`play: "follow"`); if it does not, the command offers to set it.

What the program heard stays beside the sound, `audio/line-1.wav.mouth.json`:

```json
{ "strobe": 1, "made": "9f2c…", "text": "Hello there!",
  "shapes": [[0.00,"X"],[0.12,"B"],[0.21,"C"],[0.34,"E"]], "mine": [[0.21,"D"]] }
```

`made` is the hash of the sound; `mine` holds the changes by hand, by time. Running again replaces `shapes` and leaves `mine`, which win within half a frame of their time.

## From sounds to frames

`pub fn frames(shapes, fps, at, length) -> Vec<(u32, char)>`:

- A shape shows from the frame nearest to its time.
- Nothing shorter than 2 frames at 24 a second (or 80 ms), but for `A`, which may be one: closed lips are what one notices. Too short ones go to the neighbour that lasts longer; an `A` is never thrown away.
- One frame early (a setting `ahead`, 0 to 3, 1 when left out): it looks better than being exact.
- The same shape twice becomes one key.

## Commands

- `{"do":"lip_sync","sound":"audio/line-1.wav","mouth":"mouth"}`: replaces the keys of the mouth's layer over the length of that sound; other shapes on that layer make it an error with advice (put the mouth on its own layer). One undo step.
- `{"do":"mouth","shape":"D"}`: at the present frame, sets the shape until the next one, and writes it to `mine`.
- `{"do":"mouth_edge","from":14,"to":16}`: moves a change, and writes it to `mine`.

Hearing itself runs outside the editor, on a thread: the slot `lipsync` with the audio and `text`. A slot program answers with `mouth.json`: `{"shapes":[[seconds, letter]…]}`. **Rhubarb is known by itself:** if `rhubarb` is on the PATH and the slot is empty, run `rhubarb -f json -r pocketSphinx|phonetic -d text.txt --extendedShapes GHX -o out.json in.wav` (WAV or OGG only; others are turned into WAV by our own sound reader). `phonetic` when the language is not English.

## In the window

With a sound on the timeline and a mouth in the scene: right press on the sound, **Lip sync…**: which mouth (chosen by itself if there is one), what is said (optional; taken from a caption at that place), language. A thin progress bar in the sound's row.

The mouth's layer then shows letters in its blocks, and the sound's wave stands behind them. A press on a block opens a row of the nine mouths as pictures from this very clip; press one, or type its letter. Blocks changed by hand have a small dot. Dragging the edge between two blocks moves the change. While scrubbing, a short piece of the sound is heard (use what the sound plans have for this).

Also for agents: `strobe lipsync <scene> --sound … --mouth … [--text …]`.

## Tests

1. `frames`: short shapes, a short `A`, one frame early, 12 and 24 a second, a sound that begins on frame 30.
2. `mine` survives a second run, also when the sound was changed.
3. A mouth with only `A` to `F`.
4. A small script as the slot; `rhubarb` itself only if it is installed.
5. In a head clip that moves: the mouth stays on the face on every frame (picture of four frames).
6. The window: run, change one by hand, run again, look. `scripts/hidden.sh`.
7. A short film with a voice, watched by you. Say honestly how it looks.

## Left out

Eyes and brows from the voice, making the voice (slot `voice`), mouths that are not clips.

Done when: `scripts/test.sh`
