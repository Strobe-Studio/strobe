# Maps from Tiled, and to it
<!-- dangle: depends=950 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/command-line.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/maps.rs`, `kinds.rs`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Tiled's file format is public: read "TMX Map Format" and "JSON Map Format" on doc.mapeditor.org before you begin. **Write the reader from that description, not from Tiled's source, which is GPL.**

## Goal

Whoever has maps made with Tiled brings them along, and can take them away again.

Files: new `crates/strobe-core/src/tiled/` (`mod.rs`, `read.rs`, `import.rs`, `export.rs`), new `tests/tiled.rs` with small files of our own; `crates/strobe-map/src/tiles.rs` and `crates/strobe-player/src/map.rs` (the column `flip`); `crates/strobe-cli/src/tools.rs`; `src/commands.ts`; `README.md`.

Nothing of this goes into `strobe-map` but `flip`: finished games never read Tiled's files. XML by `roxmltree` and unpacking by `flate2`, both already in `Cargo.lock`. Zstd: only if a small reader in plain Rust is at hand; else say "Save it in Tiled with zlib or CSV."

## In

`strobe map import town.tmx [--to levels/] [--try]`, also `.tmj`; in the window File, Import, and dropping the file on Files.

| Tiled | Strobe |
|---|---|
| `orthogonal`, `isometric` | `view` square, iso; tile size |
| `staggered`, `hexagonal` | refused, in words: Strobe has no such maps yet |
| Endless maps (chunks) | cut to what is used; an offset is taken off everything |
| Tile layer: CSV, base64, zlib, gzip | a layer with rows |
| Image layer, group layer | picture layer, group (946); groups in groups are joined into one name |
| Tile set, inside or `.tsx` | rows of one `.tiles.csv`; custom properties become columns |
| One picture with many tiles | cut into PNGs in `library/tiles/<set>/`, **only those that are used**, without margin and spacing |
| Flipped or turned tile | a tile of its own, `wall-x`, with `flip`: `x`, `y`, `d` (over the diagonal) or several |
| Tile animation | a clip with those frames, named like the tile |
| Object with a tile | object with a clip or picture; point: a place; rectangle: `covers` when it fits whole cells, else a filled path; polygon, polyline: `points` (944); ellipse: a path of 24 points; text: a place with the text in `data` |
| Class, template | `kind` (942), written into `levels/kinds.yaml`. A kind that is there already is not changed |
| Custom properties | `data`, typed; a link to an object becomes `@id` |
| Wang sets, terrain | left out, and said |

- **Places of objects:** in Tiled they are points of the unturned map. On isometric maps both axes count in units of the tile *height*. A tile object is held at its lower left corner (isometric: lower middle). Test these with files whose answer is worked out by hand.
- Names become words the format allows; two equal names get a number. Letters for the legend come from the tile's name, then any free one.
- **It ends with a report** of what came over and what did not: "3 layers, 212 tiles, 41 objects. Left out: 2 terrain sets, the font of 3 texts." Nothing is left out silently. A second import of the same file asks before it writes over a map that was changed since.

## Out

`strobe map export levels/hill.map.yaml --to hill.tmx`: rows as CSV layers, the tile set as `.tsx` with a picture for each tile (clips drawn at frame 1), objects, paths, groups, picture layers, kinds as classes, `data` as properties. Tiled has no heights and slopes: heights become a layer property `strobe_heights` with the rows as text, and the import reads it back. The report says so.

## Broken and hostile files

A `.tmx` comes from strangers: at most 64 MB, 1024 by 1024 cells after cutting, unpacked data at most what the size allows (stop unpacking there), pictures only inside the file's own folder or below the folder the person names, no address on the network, no XML entities. Never a panic.

## Tests

1. Small files of our own, written by hand, one for each row of the table; expected maps beside them.
2. Both views: an object in the middle of tile (2, 3) lands on `at: [2, 3]`, by hand.
3. All eight flips of one tile that looks different at each corner, by reading points of a picture.
4. Out and in again: the same map, with heights, for the example and 100 random maps.
5. Broken: cut files, a size that lies, a zlib bomb, `../` in a picture's path, 10,000 random changes. An answer in under a second.
6. By hand, when Tiled is installed: open an exported map in it, behind `bin/hidden`. If not, say so.

## Left out

Hexagonal and staggered maps, worlds, terrain sets, other editors' formats.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test tiled`.
- Every test above exists and passes, and you have looked at a picture of an imported map.
- Say plainly what you did not test. Do nothing from "Left out".
