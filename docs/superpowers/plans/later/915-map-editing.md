# Change a map: paint, fill, stamp, undo

<!-- dangle: depends=910 -->

Carries out the working part of "The map editor" in `docs/design/maps.md`, with no window.

**Goal:** everything that Strobe's window and an agent need for changing a map, in `strobe-map`, once.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/`.

## Files

`crates/strobe-map/Cargo.toml` (a feature `edit`, off by default: a game that does not change maps must not carry this), new `src/edit.rs`, `src/shapes.rs` (lines and boxes of cells), `src/check.rs`, `tests/edit.rs`; new `src/reach.rs` and `tests/reach.rs`, **outside** the feature `edit`, because games ask this too (570).

## The editor

```rust
pub struct MapEditor { map: Map, tiles: Arc<TileSet>, /* undo, selection, what is in hand */ pub limits: Limits }
impl MapEditor {
    pub fn new(map: Map, tiles: Arc<TileSet>) -> Self;
    pub fn map(&self) -> &Map;
    pub fn run(&mut self, c: Change) -> Result<(), String>;      // one undo step, unless a stroke is open
    pub fn begin(&mut self); pub fn end(&mut self);              // everything between is one step
    pub fn undo(&mut self) -> bool; pub fn redo(&mut self) -> bool;
    pub fn take_changed(&mut self) -> Option<Cells>;             // the box of cells changed since last asked
}
```

`Change` is read from JSON with `do`, as commands of scenes are. All cells are `[col, row]`.

| Change | Does |
|---|---|
| `{"do":"paint","layer":"ground","cells":[[3,2],[4,2]],"tile":"water"}` | `null` for the tile clears |
| `{"do":"line","layer":"ground","from":[0,0],"to":[7,3],"tile":"road"}` | cells in a row that touch by their sides, so a road has no gaps |
| `{"do":"box","layer":"ground","from":[0,0],"to":[3,3],"tile":"grass","outline":false}` | |
| `{"do":"fill","layer":"ground","at":[0,0],"tile":"water","everywhere":false}` | touching cells with the same tile; four neighbours |
| `{"do":"stamp","stamp":{…},"at":[2,2]}` | puts a piece of map there |
| `{"do":"height","cells":[[3,2]],"by":1}`, or `"to":2` | 0 to 35 |
| `{"do":"level","from":[0,0],"to":[4,4]}` | makes all of it as high as the first cell |
| `{"do":"clear","layer":"things","from":[0,0],"to":[4,4]}` | |
| `{"do":"resize","size":[12,8],"at":[2,0]}` | where the old map goes in the new one; what falls outside is lost |
| `{"do":"add_layer","name":"Roofs"}`, `remove_layer`, `rename_layer`, `move_layer`, `layer_flags` | as in scenes |
| `{"do":"set_view","kind":"square","size":[32,32],"up":8}` | |
| `{"do":"add_object","object":{…}}`, `change_object`, `remove_object` | `change_object` takes `id` and any fields |
| `{"do":"rename_tile","from":"grass","to":"meadow"}` | in all legends |

- A tile not in a layer's legend gets its `letter` from the tile set, or the next free character: letters first, then digits, then other printable ones. Legend entries that are no longer used stay until the file is saved.
- **Wide tiles:** painting one clears, in its layer, every tile whose cells it touches. Clearing any cell of a wide tile takes the whole tile. A wide tile that would stick out of the map is refused: "The house is 3 by 2 and does not fit here."
- In a stroke with a wide tile, the next one is put only where it does not touch the one before.
- Locked and hidden layers refuse, in the words of scenes.
- A cell change outside the map is ignored, not an error: pointers go outside all the time.

**Stamp:** `{ "size": [3, 2], "layers": { "ground": ["ggg", "g g"] }, "legend": { "g": "grass" }, "heights": ["111","111"], "objects": [] }`. `pub fn copy(&self, area: Cells, layers: &[&str]) -> Stamp` makes one. Empty cells in a stamp leave what is there; `"empty": true` clears instead. Heights come along only if the stamp has them. `turn()` and `flip()` turn it by quarters; tiles with a `slope` take the tile whose name ends in the turned direction (`ramp-north` to `ramp-east`) when there is one.

**Undo:** a step keeps only the changed cells: layer, box and the cells before and after, run-length packed; other changes keep the small part they touch. 500 steps, 16 MB at most.

## Limits

```rust
pub struct Limits { pub size: [u32; 2], pub tiles: Option<Vec<String>>, pub layers: Option<Vec<String>>, pub objects: Option<Vec<(String, u32, u32)>> } // clip, at least, at most
pub fn problems(map: &Map, tiles: &TileSet, limits: &Limits) -> Vec<Problem>;     // Problem { at: Option<[i32; 2]>, says }
```

The editor refuses what a limit forbids; `problems` says what is still missing ("The map needs one start.").

## What can be reached: reach.rs, in every build

```rust
pub struct Step<'a> { pub from: [i32; 2], pub to: [i32; 2], pub heights: [u8; 2], pub tiles: [Option<&'a Tile>; 2] }
pub fn can_walk(step: &Step) -> bool;
/// What a step costs by the tile set: None when `can_walk` says no, else the column `cost` of the cell stepped on, 1 when empty.
pub fn usual(step: &Step) -> Option<f32>;
/// Every cell that can be reached for at most `most` in all. `f32::INFINITY`: no limit.
pub fn reach(map: &Map, tiles: &TileSet, from: [i32; 2], most: f32, corners: bool, rule: &mut dyn FnMut(&Step) -> Option<f32>) -> Reach;
impl Reach {
    pub fn cells(&self) -> Vec<[i32; 2]>;                    // by row, then column; without the start
    pub fn cost(&self, cell: [i32; 2]) -> Option<f32>;       // the start: 0
    pub fn way(&self, cell: [i32; 2]) -> Option<Vec<[i32; 2]>>; // the cheapest, without the start
}
```

- `can_walk`: the top tile's `walk` is not no, and the height differs by at most 1, or a slope joins them.
- The cheapest cell first, with a heap, no recursion. The rule's `None` blocks the step. A cost under 0.01 or that is no number counts as 0.01. Equal ways: always the same one (total, then row, then column).
- Four neighbours; with `corners` also across, but not between two blocked cells.
- Keep for each cell its cost and the cell before it; work out a way only when asked. With a small `most` the memory follows the cells looked at, not the map's size.
- `check.rs` gives `reach` and `can_walk` on (`pub use`), so 950 and 990 find them there. They and 570 use this one; nobody writes a second.

## Tests

1. Each change, then undo: the map is as before. Then redo.
2. A wide tile over parts of two others removes both, and undo brings both back.
3. Fill on 1024 by 1024 takes under 100 ms in a release build and does not use recursion.
4. A line between any two cells of a 12 by 12 map is joined by sides.
5. `copy`, `turn` four times, `stamp`: nothing changed.
6. In `tests/reach.rs`, which runs without the feature: on the example the start reaches the road's end, not across the water. With `most` 3 and costs of 0.5, 1 and 2: the right cells, costs and ways, compared with a slow search on 300 random maps. A rule that blocks one cell more. The start alone when all is blocked.
7. 5,000 random changes on a small map: every one gives a map that `Map::parse` takes, and undoing all gives the first map.
8. Without the feature, `cargo tree -p strobe-map` shows only `serde` and `serde_json` and theirs.

## Left out

The pointer and the window (930), edges (940), drawing (920).

Done when: `cargo test -q -p strobe-map`, `cargo test -q -p strobe-map --all-features` and `scripts/test.sh`
