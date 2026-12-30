# Texts from a .swf
<!-- dangle: depends=576 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/flash/` (584), and plans 200, 210, 577, 578 in `done/`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 2 of the old plan 576. Sounds are 576. Frame actions are 594. Do not write them here.

## Goal

Importing a game brings its changing texts as real Strobe text shapes, with an outline when the old game used a glow or shadow as one, and turns its settings into project settings.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or the report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Files

- new `crates/strobe-cli/src/flash/words.rs`
- `crates/strobe-cli/src/flash/clips.rs`
- `crates/strobe-cli/src/flash/library.rs`
- `fonts/styles.yaml` through the existing style code
- new `crates/strobe-cli/tests/swf_texts.rs`

## Edit text

- `DefineEditText` becomes a text shape (200) with its box, size, colour and side.
- Give it a style in `fonts/styles.yaml` named after the font. Until the maker puts a font there, use `Inter`.
- Its instance name, or its `variable` such as `_root.score`, becomes a setting shown as `{score}`, with the old words as its value.
- If the name is already used by a `Clip`, write `Text` behind it and add a note.
- Input text becomes the same, with the note "Typing is not possible here."
- `DefineText` stays a drawing; put its words into the notes.
- A text that stood in the maker's own layer (577) stays in that layer.

## Filters as outlines

Glow and shadow filters do not exist in Strobe. On text they are nearly always an outline so letters stay readable on grass and sand.

- A glow or shadow that acts as an outline becomes one when: it is on text; not `INNER` or `KNOCKOUT`; `strength` is 4 or more; and for a shadow `distance` is at most 1.
- A stroke is drawn on top of the fill and half inside the letter, which would eat thin letters. So write **two** text shapes:
  - behind: `stroke` and `fill` both in the filter's colour;
  - in front: the text as it is.
  Both show the same setting.
- `width` is the filter's blur in pixels: the larger of `blur_x` and `blur_y`, times the scale of the placement. The glow reaches about half of it out from the letter, so the stroke matches.
- For a `DefineText`, which stays a drawing, do the same with its outlines.
- Every other filter gets one line in the notes for each clip that has one, with its numbers, because it says how the thing was meant to look.

## Tests

In `crates/strobe-cli/tests/swf_texts.rs`, build small `.swf` files in the test:

- An edit text with a variable: changing its setting changes the picture.
- An edit text whose name every clip already has: `Text` is added behind it with a note.
- A text with a black glow of blur 4 and strength 10: outlined 2 pixels out, the letters as thick as before, and both texts change with the setting.
- The same as a shadow at distance 0.
- A soft glow (strength 1) and a shadow at distance 5: only noted, no outline shapes.
- Input text gets the "Typing is not possible here." note.
- A `DefineText` stays a drawing and its words are in the notes.
- `strobe check` says nothing on the imported project.

By hand, with a real file if one is at hand: look at five texts and save pictures for a person. Do not claim you looked; say so in the report.

## Left out

Sounds (576), frame actions (594), buttons' words and hit areas, pictures, fonts, streamed sound (579).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_texts`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
