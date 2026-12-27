# A .swf as material: every symbol a clip, every part shared
<!-- dangle: depends=190,245,565 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also all of `crates/strobe-cli/src/flash.rs` and `flash/`, and plan 190 (perhaps in `done/`).

## Goal

`strobe import-swf game.swf <folder> --game` brings in what a `.swf` has: every symbol as a clip, also those that only code uses, with frame labels, instance names, buttons, text and sounds. A part that several movements use is **one** clip file that all of them name. Without `--game` all stays as 190 left it.

**What the import as a whole is for:** enough material that a person and an agent can make a **remastered or remixed** version. Not a copy that runs the same. So: names, parts and movements matter more than the last pixel; whatever cannot be brought in gets a line in the notes; nothing here runs old scripts.

**The order:** 584 symbols, 581 baked movements into keys, 585 scripts of an older `.fla`, 578 names and looks, 583 the proof with one character, 586 the guide to the scripts, 587 levels, 589 tables, 588 the guide for the remaster, 590 the first real game. Newer `.fla` files (580, 582) come after that; nothing waits for them.

Files: new `crates/strobe-cli/src/flash/library.rs`, `flash/media.rs`; `flash/clips.rs`, `main.rs`, `tools.rs` (one more tool, `import`); new `crates/strobe-cli/tests/swf_game.rs`; `README.md`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## What the importer does already

`play` runs a timeline, `shape` takes a matrix apart with `flip`, turn, slant and colour, `trace` draws outlines and morphs, `keys` finds tweens, and 190 makes clips of sprites. Use them. What is wrong for a game:

- 190 turns a sprite with one frame that is used once into a group, and draws plain shapes into the clip around them.
- `WIDTH` enlarges the scene and `FINER` doubles the frames. **With `--game` neither holds:** a place at 100, 50 is at 100, 50, frame 13 is frame 13, and `fps` is the movie's own. Old scripts count in both.
- A shape filled with a picture is grey today.
- Only what stands on the main timeline is looked at.

## Symbols and parts

- **Everything is brought along.** Symbols in `ExportAssets` (ActionScript 1 and 2) and `SymbolClass` (3) that never stand on a timeline are often the most important: tiles, characters, effects.
- **Every sprite is a clip,** even with one frame and used once.
- **A plain shape or text drawing becomes a clip of its own** when it stands on more than one timeline, has an exported name, or moves. The maker had it as a "graphic", which a `.swf` does not keep. In one real game 54 shapes were shared this way. Every other shape is drawn where it is.
- **Never copy a part's drawing into a clip that uses it.** That is what makes a remaster possible: change the arm once, and it is new everywhere (583 proves it).
- **Size and pivot:** the clip's `size` is the bounds of all its frames, as in 190. The `pivot` of every instance is the symbol's own zero point, so `x` and `y` in game code are what they were in the old scripts. It may lie outside the box (030 allows that).
- **Mirrored stays mirrored.** Tiles and parts are often one drawing, turned around. A matrix whose `a*d - b*c` is below 0 is `flip`; both sides negative is half a turn, not a flip. `shape` does this now; it must hold for clips, pictures, masks, and parts within mirrored parts.
- **The same instance** over following frames keeps its id: same depth, same character, never removed in between. One layer for each depth.
- Flash's own components (exports that begin with `UI`, `Scroll`, `Brdr`, `__Packages.mx` and the symbols only they use): left out, with a count. `--components` brings them.

## Names

The exported or class name, with dots as folders: `game.tiles.Grass` is `library/game/tiles/Grass.clip.json`. Else the instance's name if all its instances share it, else `Sprite 12`, by 190's rules. Better names come in 578.

`references/flash/library.csv`: `symbol,name,from,kind,file,frames,labels,used`. `symbol` is the number in the `.swf` and stays the same when the import runs again; `from` says where the name is from (`export`, `instance`, `number`); `used` counts the clips that name it. Agents look things up there, and it opens as a table.

## On the timeline

- Scenes of an ActionScript 3 movie (`DefineSceneAndFrameLabelData`): one file each. Else one scene.
- `PlaceObject`'s name is `name`, `FrameLabel` is `labels`. Frames whose actions are only `stop()`, `play()`, `gotoAndPlay` or `gotoAndStop` with a fixed label or number get `calls` (505). Any other script: a note, and 585 and 586.
- A clip that takes itself away on its last frame (`removeMovieClip(this)`, common for effects): `once`, and `ends: removes itself` in the notes.
- **Buttons** (`DefineButton2`): `up over down`, a missing one takes the one before, and the layer `hit` (505). A `DefineText` that is the same in all states becomes a text `{label}` with the setting `label` and the old words as its value. Buttons that differ only in their words: a note, not joined. Sounds: `calls` with `sound`.
- **Text:** `DefineEditText` becomes a text shape (200) with its box, size, colour and side, and a style in `fonts/styles.json` named after the font, in `Inter` until the maker puts a font there. Its instance name, or its `variable` such as `_root.score`, becomes a setting shown as `{score}`, with the old words as its value. A name that `Clip` has already gets `Text` behind it, with a note. Input text: the same, with "Typing is not possible here." Other `DefineText` stays a drawing; its words go into the notes.
- **Filters** (glow, shadow, blur) do not exist in Strobe: one line in the notes for each clip that has one, with its numbers, since it says how the thing was meant to look.

## Pictures and sounds: media.rs

- `DefineBitsLossless` and `2`, `DefineBitsJPEG2`, `3`, `4`, and `DefineBits` with `JPEGTables`, to PNG or JPEG in `library/`. Colours of `Lossless2` are already multiplied by alpha: divide.
- A shape that is only a rectangle filled with one picture becomes a `pixels` shape at the place the fill's matrix gives. Any other shape with such a fill: its outline with the picture `inside` (030, 040). A repeating fill: up to 64 copies inside, beyond that the picture's average colour, with a note.
- `DefineSound` by name into `audio/`, over 20 seconds into `music/`: MP3 as it is, raw and ADPCM as WAV.
- `DefineBinaryData` to `references/flash/data/<name>`, with an ending by its first bytes. If it begins `FWS`, `CWS` or `ZWS` and the outer file has nearly no symbols, the game is packed in there: import that one and say so.

## In the end

The first line of the output: `ActionScript 2, Flash 9, 24 frames a second, 550 by 400, 120 symbols`. Then a line for each kind with numbers. `references/flash/README.md` has all notes, grouped, each once with a count and up to 5 places.

**`--again`:** import into a folder that has something, only with this. It changes only files the import made and nobody changed since (stamps in `references/flash/import.json`), and lists the others. What stands in the lists of 578 is followed.

## Tests

Movies made with the `swf` crate, as 190's tests do:

- An exported symbol that is never placed; names with dots; two that differ only in capital letters.
- A shape in two movements: one clip, named by both. A sprite with one frame used once: a clip.
- A place at 100, 50 is at 100, 50, frame 13 is frame 13.
- Mirrored: a shape, a picture, and a part inside a mirrored part, each with a turn: corners within 0.1 of the matrix.
- A button with a larger hit area, found by `World` at that place; its word as a setting.
- An edit text with a variable, changed through `strobe play`.
- Each kind of picture, one with see-through pixels within 1 in 255; a picture in a star; a repeating one.
- Raw, ADPCM and MP3 sounds; binary data; a movie within a movie.
- `--again`: a changed clip is kept and listed, an unchanged one is written anew.
- Without `--game`: the same files as before. `strobe check` says nothing.
- By hand, with a real file: pictures of ten clips beside what the old game shows. Mend what is ours and frequent.

## Left out

Fewer keys and better tweens (581), scripts (585, 586), names from elsewhere and looks (578), levels (587), font files, video, components.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_game`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
