# Tiled import: tile layers, tile sets, flips and animation
<!-- dangle: depends=954 -->

Carries out the Tiled part of `docs/design/maps.md`, reading side that turns TMX/TMJ tile data into a Strobe map.

This is part 1 of the old plan 955. Objects and other layers are 956; import command, report and hostile files are 957; export is 958. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/command-line.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `tiles.rs`, `crates/strobe-player/src/map.rs`. **Read Tiled's "TMX Map Format" and "JSON Map Format" on doc.mapeditor.org before you begin. Write the reader from that public description, not from Tiled's source (GPL).** Use `roxmltree` and `flate2` (already in `Cargo.lock`). Zstd: only if a small reader in plain Rust is at hand; else say "Save it in Tiled with zlib or CSV."

## Goal

Read a Tiled map's tile layers, tile sets, flips and tile animations into our map format.

## Files

- new `crates/strobe-core/src/tiled/mod.rs`, `read.rs` (and `import.rs` for assembling a map)
- `crates/strobe-map/src/tiles.rs` and `crates/strobe-player/src/map.rs` — the new column `flip`
- new `crates/strobe-core/tests/tiled.rs` with small hand-written test files under `crates/strobe-core/tests/data/tiled/`

## What this part reads

| Tiled | Strobe |
|---|---|
| `orthogonal`, `isometric` | `view` square, iso; tile size |
| `staggered`, `hexagonal` | refused, in words: Strobe has no such maps yet |
| Endless maps (chunks) | cut to what is used; an offset is taken off everything |
| Tile layer: CSV, base64, zlib, gzip | a layer with rows |
| Tile set, inside or `.tsx` | rows of one `.tiles.csv`; custom properties become columns |
| One picture with many tiles | cut into PNGs in `library/tiles/<set>/`, **only those that are used**, without margin and spacing |
| Flipped or turned tile | a tile of its own, `wall-x`, with `flip`: `x`, `y`, `d` (over the diagonal) or several |
| Tile animation | a clip with those frames, named like the tile |

- Names become words the format allows; two equal names get a number. Letters for the legend come from the tile's name, then any free one.
- The `flip` value is kept in `strobe-map` and drawn by `strobe-player` (turn and mirror the picture accordingly).
- Reading must not panic on malformed input; the full hostile-file limits and tests are in 957, but never use recursion without a bound and reject sizes that lie.

## Tests

In `crates/strobe-core/tests/tiled.rs` with small files of our own:

1. One file for each row of the table above.
2. Both views: view and tile size come over correctly.
3. Endless chunks are cut to what is used with the offset taken off.
4. Image cutting writes only used tiles, without margin or spacing.
5. All eight flips of one tile that looks different at each corner, by reading points of a rendered picture.
6. A tile animation becomes a clip with those frames.
7. Names become valid Strobe words; duplicates get numbers; legend letters start from tile names.
8. Staggered and hexagonal maps are refused with a clear message.

## Left out

Image and group layers (956), objects, classes, templates and properties (956), the import command and report (957), hostile-file hardening and tests (957), export (958).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test tiled`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
