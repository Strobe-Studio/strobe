# Tiled import: objects, kinds, properties, paths and layers
<!-- dangle: depends=955 -->

This is part 2 of the old plan 955. Tile layers/tile sets/flips/animation are 955. Command, report and hostile files are 957. Export is 958. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/tiled/read.rs`, `import.rs`, `crates/strobe-core/src/kinds.rs` (942), `crates/strobe-map/src/format.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Bring Tiled's image/group layers, objects, paths, kinds/classes, templates, custom properties and links into our map format.

## Files

- `crates/strobe-core/src/tiled/read.rs`, `import.rs`
- `crates/strobe-core/tests/tiled.rs` and small files under `crates/strobe-core/tests/data/tiled/`
- `crates/strobe-core/src/check.rs` only if a new check finding is needed

## What this part reads

| Tiled | Strobe |
|---|---|
| Image layer, group layer | picture layer, group (946); groups in groups are joined into one name |
| Object with a tile | object with a clip or picture |
| Point | a place |
| Rectangle | `covers` when it fits whole cells, else a filled path |
| Polygon, polyline | `points` (944) |
| Ellipse | a path of 24 points |
| Text | a place with the text in `data` |
| Class, template | `kind` (942), written into `levels/kinds.yaml`. A kind that is there already is not changed |
| Custom properties | `data`, typed |
| Link to an object | `@id` |

Wang sets and terrain are left out, and said in the report (957).

**Places of objects:** in Tiled they are points of the unturned map. On isometric maps both axes count in units of the tile *height*. A tile object is held at its lower left corner (isometric: lower middle). Test these with files whose answer is worked out by hand.

## Tests

In `crates/strobe-core/tests/tiled.rs`, with small files of your own:

1. One file for each row of the table above, with expected Strobe map beside each.
2. Both views: an object in the middle of tile (2, 3) lands on `at: [2, 3]`, worked out by hand.
3. A tile object is held at its lower left corner in square view and lower middle in isometric view.
4. A rectangle that fits whole cells becomes `covers`; one that does not becomes a filled path.
5. A polygon, a polyline, a 24-point ellipse and a text object each produce the right Strobe object and `data`.
6. A class and a template become a kind in `levels/kinds.yaml`; a kind that already exists is not changed.
7. Typed custom properties become `data`; a link to another object becomes `@id`.
8. Groups in groups are joined into one group name; image layers become picture layers.

## Left out

Tile layers/tile sets/flips/animation (955), the import command, report and hostile files (957), export (958), Wang sets/terrain.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test tiled`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
