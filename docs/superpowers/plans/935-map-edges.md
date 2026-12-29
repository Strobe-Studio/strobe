# Edges that fit themselves: rules, drawing and checks
<!-- dangle: depends=949 -->

Carries out "Edges that fit themselves" of `docs/design/maps.md`, engine side.

This is part 1 of the old plan 935. The window page and example tiles are 952. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `tiles.rs`, `crates/strobe-player/src/map.rs`, `crates/strobe-core/src/check.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Paint water into grass and the right shore tiles appear. The rules live in `strobe-map`, so a finished game has them too.

## Files

- new `crates/strobe-map/src/edges.rs`
- `crates/strobe-map/src/tiles.rs`, `edit.rs`
- `crates/strobe-player/src/map.rs` — which picture is shown
- `crates/strobe-core/src/check.rs`
- new `crates/strobe-map/tests/edges.rs`
- `examples/first-bounce/levels/` and `library/tiles/`

## How it is kept

**The map stays simple:** its rows say `water` and `grass`, never `water-corner-3`. Which picture a cell shows is worked out from its neighbours when it is drawn. So an agent writes plain rows, a merge of two changes cannot leave wrong corners, and rules can be changed later for all maps at once.

The tile set gets the column `edges`:

| `edges` | Meaning | Pictures |
|---|---|---|
| empty | the tile always looks the same | `show` |
| `sides` | looks at its four sides: roads, fences, walls, rivers | up to 16 |
| `blob` | looks at sides and corners: water, cliffs, carpets | up to 47 |

and the column `with`: names of tiles, with spaces between, that count as the same (a bridge joins a road). The map's edge counts as the same.

`show` is then a folder or a sheet:

- **A folder** `library/tiles/water/` with pictures or clips named after the neighbours that are the same: `none`, `n`, `ne`, `nes`, `nesw` … for the sides, always in the order n, e, s, w. For `blob`, corners follow after a dash, again clockwise, and only where both sides next to them are there: `nesw-nw` has only the corner between north and west filled in.
- **A sheet**, one PNG, with `sheet` in another column: `16` is 4 by 4 and `47` is 8 by 6. The order of the cells is a constant table in `edges.rs` with a comment that draws it. `47` uses the order of the 47 names sorted by number of sides, then by name; the last cell is empty.

**When a picture is missing,** use the nearest there is: without its corners; then turned from another by quarters if the column `turn` says yes (square view only: a turned isometric picture is wrong); then `none`. So a person can start with 6 pictures and add more.

**Several looks:** the column `also` names more pictures for the same place, with spaces between: `grass2 grass3:0.1` (the number is how often, 1 when left out). The choice comes from a hash of the column, the row and the tile's name, so it never changes by itself and is the same for everyone.

Heights: a neighbour at another height does not count as the same, unless a slope joins the two.

## Functions

```rust
pub fn neighbours(map: &Map, tiles: &TileSet, layer: usize, col: i32, row: i32) -> u8;    // bit 0 n, 1 ne, 2 e … 7 nw
pub fn shown<'a>(tiles: &'a TileSet, tile: &str, around: u8, col: i32, row: i32) -> Shown<'a>;  // file, cell of a sheet, quarter turns
```

`MapEditor::take_changed` widens its box by one cell all around. The player's kept blocks use `shown`; a tile set is worked out once into a table of 256 entries for each tile, so drawing costs nothing more.

`strobe check` says how many places of an edged tile have no picture ("water has 9 of its 47 edges. The others use the nearest one."), as a note and not as an error.

## The example

Draw as SVG in the example's tile set: `water` as `blob` with the 13 most used pictures, `road` as `sides` with 6. Plain flat colors in the example's style, 64 by 32.

## Tests

In `crates/strobe-map/tests/edges.rs` (and existing player/core tests):

1. Every one of the 256 combinations gives a name; there are exactly 47 different ones for `blob` and 16 for `sides`.
2. A lake of 3 by 3 with one more cell on a corner: the names of all ten, written out in the test.
3. The map's edge, `with`, a height next to it, and a slope.
4. The nearest picture with only `none`, `n`, `ns` there.
5. 10,000 cells with `grass3:0.1`: between 8% and 12%, and the same again.
6. The rows of the map never hold an edge name, after 1,000 random strokes.
7. A picture from `strobe render` of a lake, a road with a crossing and a cliff, isometric. Save the picture's path for a person; do not claim you saw it.

Done when: `cargo test -q -p strobe-map --all-features`

## Left out

Window edge page (952), edges between two special tiles (948), rules written by hand, drawing missing pictures with AI (790).

## When you are done

- Quick check while working: `cargo test -q -p strobe-map --all-features`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
