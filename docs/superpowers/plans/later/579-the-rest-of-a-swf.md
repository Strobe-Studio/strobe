# The rest of a .swf: buttons, pictures, data
<!-- dangle: depends=574 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/flash/` and plans 584 and 576 (perhaps in `done/`).

## Goal

What 584 and 576 left out because the first game did not need it: buttons with hit areas and words, pictures and shapes filled with them, masks, scenes, binary data.

Files: `crates/strobe-cli/src/flash/clips.rs`, `flash/media.rs`, `flash/library.rs`; new `crates/strobe-cli/tests/swf_rest.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## On the timeline

- Scenes of an ActionScript 3 movie (`DefineSceneAndFrameLabelData`): one file each. Else one scene.
- **Buttons** (`DefineButton2`): `up over down`, a missing one takes the one before, and the layer `hit` (505). A `DefineText` that is the same in all states becomes a text `{label}` with the setting `label` and the old words as its value. Buttons that differ only in their words: a note, not joined. Sounds: `calls` with `sound`.
- **Masks:** a clip depth becomes a folder with a `mask` layer and the layers it covers (180).

## Pictures and sounds: media.rs

- `DefineBitsLossless` and `2`, `DefineBitsJPEG2`, `3`, `4`, and `DefineBits` with `JPEGTables`, to PNG or JPEG in `library/`. Colours of `Lossless2` are already multiplied by alpha: divide.
- A shape that is only a rectangle filled with one picture becomes a `pixels` shape at the place the fill's matrix gives. Any other shape with such a fill: its outline with the picture `inside` (030, 040). A repeating fill: up to 64 copies inside, beyond that the picture's average colour, with a note.
- `DefineBinaryData` to `references/flash/data/<name>`, with an ending by its first bytes. If it begins `FWS`, `CWS` or `ZWS` and the outer file has nearly no symbols, the game is packed in there: import that one and say so.

## Tests

- A button with a larger hit area, found by `World` at that place; its word as a setting.
- Each kind of picture, one with see-through pixels within 1 in 255; a picture in a star; a repeating one.
- A mask: a picture of it matches a scene written by hand. Binary data; a movie within a movie. Two scenes.
- `strobe check` says nothing.

## Left out

Font files, video, components, newer `.fla` files (580).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_rest`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
