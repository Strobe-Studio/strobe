# Opening a newer .fla: its drawings, pictures and sounds
<!-- dangle: depends=590 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also all of `crates/strobe-cli/src/flash.rs` and `flash/`, and the plan of 190 (in `done/`).

## Goal

`strobe import-fla <file.fla> <folder>` opens a `.fla` of Flash CS5 or later and brings its drawings, pictures and sounds into a project's library, with the folders and names the maker gave them. Clips and timelines follow in 582.

**Nothing waits for this plan.** The import works without it from a `.swf` and an older `.fla` (584, 585). A newer `.fla` is better material where there is one: readable XML with real names and folders, and tweens that are still tweens. What the import is for is said in 584; the same holds here.

Files: new `crates/strobe-cli/src/flash/xfl/mod.rs`, `open.rs`, `shape.rs`, `media.rs`; `crates/strobe-cli/src/main.rs`, `tools.rs` (the tool `import` takes this too), `Cargo.toml`; new `crates/strobe-cli/tests/xfl.rs`; `README.md`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Opening: open.rs

| First bytes | |
|---|---|
| `PK` | this plan |
| `D0 CF 11 E0` | 585's way, as it is |
| a folder, or an `.xfl` file | the same XML lying open: read it from there |

It is a zip, but **do not trust its list at the end.** In a real file that list's own address was 54 bytes off, one name was in it once and in the file twice, and usual zip readers refused it, while every part was whole. So write 100 lines here with `miniz_oxide`:

1. From the start, walk the local headers (`PK\3\4`): method 0 or 8, sizes, name, data. Check the sum (CRC-32). A bad one: a note with its name, and go on.
2. If a header has no sizes (bit 3 of the flags): take them from the list at the end, found by its marks `PK\1\2`, not by its address.
3. After damage, look for the next `PK\3\4`.
4. The same name twice: the last one counts. Names use `/` and `\` mixed (`LIBRARY/sound\hit.mp3`): one form inside.
5. Limits: 2 GB in all, 100,000 parts, 200 MB for one; the names go through the same check as in `Project::resolve`.

XML with `quick-xml = "0.43"` (MIT). Read by local names; an unknown element is a note, counted once, never an error. Files may begin with a byte mark; some parts are empty.

- `DOMDocument.xml`: `width`, `height`, `frameRate` (24 when left out), `backgroundColor` (`#FFFFFF`), `folders`, `fonts`, `media`, `symbols` (`Include href`: the files in `LIBRARY/`), `timelines`.
- `DOMSymbolItem`: `name` (with folders), `symbolType` (`graphic`, `button`; left out: a movie clip), `linkageExportForAS`, `linkageClassName`.

## Names

`name` `units/soldier/front/walk` becomes `library/units/soldier/front/walk.clip.json`. Folders stay as they were: they are the best description there is. Only what `clip_path` (090) refuses is changed. The old name goes into `references/flash/library.csv` (584), with `from` as `fla`; the class name, when there is one, into one more column `class`.

## Shapes: shape.rs

`DOMShape` has `fills` and `strokes` with numbers from 1, and `edges`. What `trace` in `flash.rs` does for SWF does the rest: put together the edges of each fill from both sides. Turn XFL's edges into the same `Edge` and use it; do not write a second one. The result is an SVG as today, in the movie's own size.

An `Edge`: `fillStyle0`, `fillStyle1`, `strokeStyle` (left out: none) and a text `edges`, with coordinates in twentieths of a pixel:

| Text | Means |
|---|---|
| `!10 20` | go to |
| `|10 20` or `/10 20` | line to |
| `[5 5 10 20` | curve to 10 20, bent towards 5 5 (quadratic). Also with `]` |
| `S4` behind a point | what was selected: skip it |

Numbers are `12`, `-12`, `63.5` or `#3F.18`: hexadecimal with parts of 256. The part before the point is a signed number of 24 bits: `#FFFFFF.C5` is -1 + 197/256. Spaces may be missing between a number and the next sign.

**An `Edge` that has only `cubics` is a second telling of the same lines. Leave it out.** In one real file it was 75,000 of 91,000 edges.

Fills: `SolidColor` (`color` left out: black; `alpha` 0 to 1), `LinearGradient`, `RadialGradient` with `Matrix` (its square is 1638.4 pixels wide, as in SWF), `focalPointRatio`, `spreadMethod`, `BitmapFill bitmapPath` (the item's name). Strokes: `SolidStroke` `weight` (1 when left out), `caps`, `joints`; `solidStyle="hairline"` is 1 wide; others (dashed, ragged) as solid with a note.

`DOMRectangleObject` and `DOMOvalObject`: `x y objectWidth objectHeight` in pixels, corner radii, their own `fill` and `stroke`, then the `matrix`. **`DOMGroup`:** its `members` have their final places already; do not add the group's own matrix a second time.

A plain rectangle or ellipse with a plain fill may become a `rect` or `ellipse` shape; everything else is `art`.

## Pictures and sounds: media.rs

`DOMBitmapItem`: when `href` is a file in `LIBRARY/` with the first bytes of a PNG, JPEG or GIF, take that. Else `bin/<bitmapDataHRef>`, in Flash's own form, little-endian:

```
2  03 05
2  bytes in a row          2  width      2  height
4  left   4  right   4  top   4  bottom          in twentieths
1  has see-through parts   1  is packed
   not packed: the rows
   packed: pieces, each 2 bytes length and that many bytes, until a length of 0. All pieces together are one zlib stream
```

Every pixel is `alpha red green blue`, with the colours **already multiplied** by alpha: divide before writing the PNG. Without see-through parts alpha counts as 255. A `.dat` that begins `FF D8` is a JPEG. This form was tried on 34 pictures and fitted to the byte. Check `row * height` against what came out, or a note. To `library/<name>.png`.

`DOMSoundItem`: `href` in `LIBRARY/` when it is there: the original file as it was. Else `bin/<soundDataHRef>`: MP3 frames (`FF Ex` or `FF Fx`) are written as `.mp3`; other data is raw, 16 bit little-endian, by `format="44kHz 16bit Stereo"` and `sampleCount` (check the size: samples × channels × 2), written as `.wav`. 8 bit is without sign. To `audio/<name>`, over 20 seconds to `music/`.

`DOMFontItem`: a list in the notes, "Verdana is used by 14 texts. Put its file in fonts/." Fonts cannot be taken out.

## Tests (`tests/xfl.rs`)

A helper builds a `.fla` from texts and bytes: no file lies in the repository.

- The list at the end moved by 54 bytes; missing; a part with a wrong sum in the middle; a name twice; mixed slashes; `../` in a name.
- Each kind of number in `edges`, no spaces, `S` marks, `cubics` left out.
- Two fills that share a line; a hole; a gradient; the SVG compared with one made by `trace` from the same shape in a small SWF.
- A picture packed in 3 pieces and one not packed, both with see-through pixels, read back from the PNG within 1 in 255.
- Raw sound and MP3 frames. A rectangle with round corners.
- An older `.fla` still goes 585's way. 5,000 damaged files: no panic.
- By hand, if the user has a real one on this computer: time, number of items, notes. Look at 20 drawings.

## Left out

Timelines, instances, text, buttons (582), older files (585), the guide to scripts (586), filters, video, writing `.fla` files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test xfl`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
