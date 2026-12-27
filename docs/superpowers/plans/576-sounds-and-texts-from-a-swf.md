# Sounds, texts and frame actions out of a .swf
<!-- dangle: depends=536 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/flash/` (584, 577, 578), plans 200, 210, 505 and 536 (perhaps in `done/`).

## Goal

The import of a game (584) also brings its sounds, its changing texts as real text with an outline where they had one, and what frames did by themselves.

Files: new `crates/strobe-cli/src/flash/media.rs`, `flash/words.rs`; `flash/clips.rs`, `flash/library.rs`; new `crates/strobe-cli/tests/swf_words.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Sounds: media.rs

- `DefineSound` by name into `audio/`, over 20 seconds into `music/`: MP3 as it is, raw and ADPCM as WAV.
- A name that is not there: `sound-12`. `library.csv` lists them with the kind `sound`.
- `StartSound` on a frame: `calls` with `sound` (505) in that clip. Volume and repeats that differ from "once, as loud as it is": a note.

## Texts: words.rs

- **Text:** `DefineEditText` becomes a text shape (200) with its box, size, colour and side, and a style in `fonts/styles.json` named after the font, in `Inter` until the maker puts a font there. Its instance name, or its `variable` such as `_root.score`, becomes a setting shown as `{score}`, with the old words as its value. A name that `Clip` has already gets `Text` behind it, with a note. Input text: the same, with "Typing is not possible here." Other `DefineText` stays a drawing; its words go into the notes.
- **Filters** (glow, shadow, blur) do not exist in Strobe. Old games use them mostly on text, and there nearly always as an outline: letters stay readable on grass and sand.
  - **A glow or shadow that acts as an outline becomes one:** on text, not `INNER` or `KNOCKOUT`, `strength` 4 or more, and for a shadow a `distance` of at most 1. A stroke is drawn on top of the fill and half of it inside the letter, which would eat thin letters, so write **two** text shapes: behind, `stroke` and `fill` in the filter's colour; in front, the text as it is. Both show the same setting. `width` is the filter's blur in pixels (the larger of `blur_x` and `blur_y`), times the scale of the placement: the glow reaches about half of it out from the letter, and so does the stroke. For a `DefineText`, which stays a drawing, the same with its outlines.
  - Every other filter: one line in the notes for each clip that has one, with its numbers, since it says how the thing was meant to look.

A text that stood in the maker's own layer (577) stays in that layer.

## Frame actions

Frames whose actions are only `stop()`, `play()`, `gotoAndPlay` or `gotoAndStop` with a fixed label or number, or one call without arguments (`knife()`, `_root.shoot()`), get `calls` (505): `{"at":8,"call":"knife"}`. Several of them in a row on one frame are several calls. Where 584 made `hold` or `once` of a `stop()`, that stays and no call is written. If the frame has anything else in it, only a note: the script is in `references/flash/scripts/` (585).

## Tests

- Raw, ADPCM and MP3 sounds, each decoded again and compared; one on a frame.
- An edit text with a variable: its setting changes the picture. A name that every clip has.
- A text with a black glow of blur 4 and strength 10: outlined 2 pixels out, the letters as thick as before, and both texts change with the setting. The same as a shadow at distance 0. A soft glow (strength 1) and a shadow at distance 5: only noted.
- A frame with `stop()`; with `knife()`; with both; with an `if`.
- `strobe check` says nothing. By hand, with a real file: listen to nothing, but compare lengths; look at five texts.

## Left out

Buttons' words and hit areas, pictures, fonts, streamed sound beyond what the importer does today (579).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_words`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
