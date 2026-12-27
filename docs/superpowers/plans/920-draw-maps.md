# Draw maps, with the right things in front

<!-- dangle: depends=912 -->

Carries out "What is in front", "Tall things" and "Large maps" of `docs/design/maps.md`.

**Goal:** a scene can show a map, square or isometric, with tiles and moving clips sorted together, at 60 pictures a second on a map of 256 by 256.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `.agents/skills/scene-format/SKILL.md`, `crates/strobe-map/src/`, `crates/strobe-player/src/paint.rs` (`Kind::Clip`, steps, the kept meshes of art), `play.rs` (`Clock`).

## Files

`crates/strobe-player/Cargo.toml` (`strobe-map`, without `edit`); `format.rs` (`Kind::Map`); new `crates/strobe-player/src/map.rs`; `paint.rs`; `art.rs` (`Library`); new `crates/strobe-map/src/order.rs`; `crates/strobe-core/src/project.rs` and `check.rs` (reading what a scene uses); `crates/strobe-gpu/tests/picture.rs`; the template's `maps` skill.

## A map in a scene

```json
{"id":"shape-1","kind":"map","name":"map","src":"levels/hill.map.json","x":0,"y":0,"w":1280,"h":720,"look":[4,2],"zoom":1.5}
```

- The box is a window onto the map, and cuts off what is outside it. It has no colors of its own; `opacity`, `blend`, `tint` and `tone` work on all of it. `inside`, `fill`, `stroke` are errors.
- `look`: the place on the map, in columns and rows, that is in the middle of the box, at height 0. `zoom`: 1 shows a tile at its own size. Left out: the middle of the map and 1.
- Between two keys, `look` and `zoom` are mixed, so a camera move over a map needs no code.
- `Library` gets `maps` and `tiles`. Reading a scene's files goes on into the map: the tile set, everything its tiles show, and the clips of its objects.

## What is in front

New in `strobe-map`, because it is only sums and can be tested without drawing:

```rust
/// A box standing on the map: columns, rows and heights it takes up, and which layer it is from.
pub struct Item { pub from: [f32; 3], pub to: [f32; 3], pub layer: u16, pub what: u32 }
/// The order to draw them in, back to front.
pub fn order(view: &View, items: &mut Vec<Item>);
```

**The rule for two boxes A and B, isometric.** Look at each of the three directions (column, row, height). If A ends at or before where B begins, that direction says "A is behind". If B ends at or before where A begins, it says "B is behind".

- Some say A is behind, none says B: draw A first. And the other way round.
- They disagree: the two cannot cover each other on the screen. Any order.
- None says anything (the boxes overlap, as when a character stands in a doorway): compare the middles' column + row, then the layer, then `what`.

Sorting by one number is right only when everything is one tile large. So:

1. Items of one cell are sorted by `col + row`, then height, then layer. This is nearly everything.
2. Wide items, and things between two cells, are put in by the rule: collect the pairs whose pictures overlap on the screen (use strips of the screen to find them), and sort so that each pair is right.
3. Three things can each be in front of the next, in a circle. Then take the one with the smallest middle and go on. Never loop.

**Square view:** by layer; from the first layer with a tile that has `high` on, tall tiles and objects are sorted together by the row where their foot ends, then by layer.

What the items are: each cell's **ground** (height 0 to its height, with the flat tiles of all layers and its cliff sides) is one item. Each tile with `high` is one, from its ground to its top. Each object is one: as wide as its clip's settings say in `data.covers`, else 0.6 by 0.6 around its place, so that two of them side by side do not overlap.

## Drawing

- A tile whose `show` is a clip is drawn as an instance of it with the tile's `set` (060).
- A tile's picture is drawn at its own size, its lower middle on the front corner of the cells it covers (isometric) or on their lower edge (square), plus `dx` and `dy`.
- **Cliffs:** a cell that is higher than its front neighbours shows its sides. If the tile set has the tile's name with `-side-left` and `-side-right`, those are repeated for each step; otherwise the sides are the average color of the tile's picture, at 80% and 60% brightness.
- Clips as tiles play in step with each other from the scene's clock (`passed`), so water moves as one.
- **Only what is seen:** from the box's four corners find the range of columns and rows, widened by the highest height and the tallest and widest tile in the set. Work out that margin once for each tile set.
- **Kept:** the order of the cells, and the triangles of tiles that do not move, in blocks of 16 by 16 cells for each zoom step, until the map changes. A block with a wide tile across its edge, or with moving things in it, is put together anew with them; the others are copied whole. `Painter` already keeps meshes of art; keep these beside them, at most 64 MB, the oldest go first.
- Tiles that are pixel pictures: neighbours must meet without a line between them. Round the map's corner to whole screen pixels, and draw cells with `crisp` pictures at whole steps of zoom when the zoom is within 2% of one.
- The painter draws; `strobe render`, the window and the web player get maps through the same code.

`Painter` takes moving things from outside: `Placed { map: shape id, at: [f32; 3], covers: [f32; 2], clip: … }`, a list that is empty for a plain scene. Game code (500 to 590) fills it. If those plans have named this already, use their name.

## Coloured tiles

A game shows for a while where one can walk or shoot. `Painter` takes these from outside too, beside `Placed`; they are never in a file:

```rust
pub struct Mark { pub map: String /* shape id */, pub cells: Vec<[i32; 2]>, pub color: [u8; 4] }
```

- Each cell is filled on its **top**, with its height and slope (`View::corners` with the height of each corner), over the ground and the flat tiles of all layers, and **under** everything that stands: tiles with `high`, objects, moving things.
- Isometric: a mark belongs to its cell's ground item and is drawn right after it, before the next item. So a hill in front hides it, as it hides the ground. Square: after the last flat layer, before the tall tiles and objects.
- Several marks on one cell: in the order of the list, the later on top. Cells outside the map are ignored. The same cell twice in one mark is filled once, or it would be darker.
- Neighbours meet without a line between them, by the rounding above.
- A block of 16 by 16 with a mark is put together anew when its marks change, as with moving things. While they stay the same, keep that too: a game shows the same marks for seconds.

## Tests

1. `order` against a slow method for 2,000 random sets of up to 12 boxes with sizes from 0.3 to 4: every pair that overlaps on the screen is in the order the rule gives, unless it is part of a circle.
2. The cases that games get wrong, one test each: a 3 by 2 house with a character in front of each of its four sides; the same character walking past it in 40 steps; a character behind a cliff of two steps; one on top of it; one under a bridge that is 2 steps up; two wide things in an L.
   Two tiles from one clip, with another `set`.
3. `strobe-gpu/tests/picture.rs`: 3 by 3 blocks of different colors with heights, read back at six points.
4. `look` and `zoom` in a tween, halfway.
   Marks, by reading points of a picture, in both views: over a flat tile of a second layer, on a slope, under a tree and a character on the same cell, hidden behind a cliff, two marks on one cell, one cell twice in a mark. Marks taken away: the first picture again, exactly.
5. The example map as a picture, square and isometric, from the same file: `strobe render` both and look at them. No lines between the tiles at zoom 1, 1.37 and 2.
6. Speed, by hand: a 256 by 256 map with 3 layers, 1920 by 1080, 50 moving objects, 400 marked cells, looking around. Write the time for one picture in a release build in the report. Aim for under 6 ms on this machine; over 12 ms is not done.

## Left out

Changing maps, picking tiles with the pointer in the window (930), light and shadow, seeing through what stands in front of the hero (a game can fade a tile itself).

Done when: `cargo test -q -p strobe-map -p strobe-player -p strobe-gpu` and `scripts/test.sh`
