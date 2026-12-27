# A .swf as material: every symbol a clip, every part shared
<!-- dangle: depends=551 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also all of `crates/strobe-cli/src/flash.rs`, and `docs/design/library.md` once more for clips.

## Goal

`strobe import-swf game.swf <folder> --game` brings in the drawings and movements of a `.swf`: every symbol as a clip, also those that only code uses. A part that several movements use is **one** clip file that all of them name. Without `--game` nothing changes.

**What the import is for:** material for a **remastered or remixed** version. Not a copy that runs the same. Names, parts and movements matter more than the last pixel; what cannot be brought in gets a line in the notes; nothing here runs old scripts.

**What follows:** 585 scripts and names from an older `.fla`, 577 the maker's own keys, 578 looks, 583 the proof with one character, 576 sounds and texts. Everything else about old games is in `later/`.

Files: `crates/strobe-cli/src/flash.rs` (reading, some functions made reachable), new `crates/strobe-cli/src/flash/clips.rs`, `flash/library.rs`; `main.rs`; new `crates/strobe-cli/tests/swf_game.rs`; `README.md`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## What the importer does already

`play()` runs a timeline and gives what stands on it for each frame. `Movie::open` goes into sprites and flattens them. `Movie::shape` takes a matrix apart with `flip`, turn, slant and colour. `trace` draws outlines and both ends of a morph shape, `keys()` finds even tweens. Use them; do not write them again. What is wrong for a game:

- Sprites are opened up. Here each stays a clip of its own.
- `WIDTH` enlarges the scene and `FINER` doubles the frames. **With `--game` neither holds:** a place at 100, 50 is at 100, 50, frame 13 is frame 13, and `fps` is the movie's own. Old scripts count in both.
- Only what stands on the main timeline is looked at.

## Symbols and parts

- **Everything is brought along.** Symbols in `ExportAssets` (ActionScript 1 and 2) and `SymbolClass` (3) that never stand on a timeline are often the most important: tiles, characters, effects.
- **Every sprite is a clip,** even with one frame and used once.
- **A plain shape or text drawing becomes a clip of its own** when it stands on more than one timeline, has an exported name, or moves. Every other shape is drawn where it is.
- **Never copy a part's drawing into a clip that uses it.** That is what makes a remaster possible: change the arm once, and it is new everywhere (583 proves it).
- **Size and pivot:** the clip's `size` is the bounds of all its frames; its shapes move to fit. The `pivot` of every instance is the symbol's own zero point, so `x` and `y` in game code are what they were in the old scripts. It may lie outside the box (030 allows that).
- **Mirrored stays mirrored.** A matrix whose `a*d - b*c` is below 0 is `flip`; both sides negative is half a turn, not a flip. `shape` does this; it must hold for clips and for parts within mirrored parts.
- **The same instance** over following frames keeps its id: same depth, same character, never removed in between. One layer for each depth, and `keys()` for each layer alone, so that one part that jumps does not break the tweens of the others.
- **Shape tweens** stay: an `art` shape with `to`, and `mix` from the ratio. A colour change is `opacity` when it is only alpha, else `tint` or `tone`, as today. A blend mode is `blend`.
- **Buttons** come in as clips with `up`, `over` and `down` at frames 1, 2 and 3; a missing state takes the one before it. Their hit area, words and sounds are left for later (579), with a note.
- **Masks** need folders of layers, which are not there yet: the mask itself is not drawn, what it covered is drawn whole, and the note says which clip.
- Flash's own components (exports that begin with `UI`, `Scroll`, `Brdr`, `__Packages.mx`, and the symbols only they use): left out, with a count. `--components` brings them.

**Playing.** A sprite runs by itself from the frame it was placed on, which is Strobe's default. In ActionScript 1 and 2, where a frame's actions are only `stop()`: on the first frame the instance gets `"play":"hold"`, on the last one `"once":true`. On frames between: a note. A last frame that is only `removeMovieClip(this)` or `this.removeMovieClip()` is `once` too, and the note says "removes itself": that is how effects end. Other actions: noted with frame and clip.

## Names

The exported or class name, with dots as folders: `game.tiles.Grass` is `library/game/tiles/Grass.clip.json`. Else the instance's own name if all its instances share it, else `Sprite 12`, `Shape 7`, `Button 3` with the number from the `.swf`.

A name stays as written ("Play button"), without the characters file systems refuse (`/ \\ : * ? " < > |` and those below space), at most 80 long; two that are the same without regard to capitals get " 2". Put this into `Project` as `pub fn clip_path(name) -> Result<String, String>` in `crates/strobe-core/src/project.rs`; 090 uses it later.

`PlaceObject`'s name is `name`, `FrameLabel` is `labels`.

`references/flash/library.csv`: `symbol,name,from,kind,file,frames,labels,used`. `symbol` is the number in the `.swf`; `from` says where the name is from (`export`, `instance`, `number`); `used` counts the clips that name it.

## In the end

The first line of the output: `ActionScript 2, Flash 9, 24 frames a second, 550 by 400, 120 symbols`. Then a line for each kind with numbers. `references/flash/README.md` has all notes, grouped, each once with a count and up to 5 places. The main timeline becomes one scene. A folder that has something in it is refused; 578 brings a way to import again.

## Tests

The SWF tests in the crate build small movies in code with the `swf` crate; do the same:

- An exported symbol that is never placed; names with dots; two that differ only in capital letters.
- A shape in two movements: one clip, named by both. A sprite with one frame used once: a clip. A sprite in a sprite.
- A place at 100, 50 is at 100, 50, frame 13 is frame 13.
- Mirrored: a shape, and a part inside a mirrored part, each with a turn: corners within 0.1 of the matrix, in every frame.
- One part that jumps while three others move evenly: the three have two keys each.
- A morph shape with an even ratio: two keys. A fade.
- A sprite that stops at its first frame, at its last, one that removes itself.
- Without `--game`: the same files as before. `strobe check` says nothing about the result.
- By hand, with a real file if the person named one: pictures of ten clips (`strobe render` of a scene that holds them) beside what the old game shows. Mend what is ours and frequent.

## Left out

Sounds and real text (576), pictures, hit areas of buttons, filters, components, binary data (579), masks, scripts (585), fewer keys (577, 581).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test swf_game`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
