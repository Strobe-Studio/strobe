# Changing a map: core edits and undo
<!-- dangle: depends=922,596 -->

Carries out the working part of "The map editor" in `docs/design/maps.md`, with no window.

This is part 1 of the old plan 915. Stamps, objects changes and limits are 916. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Everything the map editor needs to change cells, heights, layers, view and tiles, in `strobe-map`, once. No window.

## Files

- `crates/strobe-map/Cargo.toml` — a feature `edit`, off by default: a game that does not change maps must not carry this
- new `crates/strobe-map/src/edit.rs`
- new `crates/strobe-map/src/shapes.rs` — lines and boxes of cells
- new `crates/strobe-map/tests/edit.rs`

## The editor

```rust
pub struct MapEditor { map: Map, tiles: Arc<TileSet>, /* undo, selection, what is in hand */ }
impl MapEditor {
    pub fn new(map: Map, tiles: Arc<TileSet>) -> Self;
    pub fn map(&self) -> &Map;
    pub fn run(&mut self, c: Change) -> Result<(), String>;      // one undo step, unless a stroke is open
    pub fn begin(&mut self); pub fn end(&mut self);              // everything between is one step
    pub fn undo(&mut self) -> bool; pub fn redo(&mut self) -> bool;
    pub fn take_changed(&mut self) -> Option<Cells>;             // the box of cells changed since last asked
}
```

`Change` is read from JSON with `do`, as commands of scenes are. All cells are `[col, row]`. (`Limits` and the `pub limits: Limits` field are added in 916.)

| Change | Does |
|---|---|
| `{"do":"paint","layer":"ground","cells":[[3,2],[4,2]],"tile":"water"}` | `null` for the tile clears |
| `{"do":"line","layer":"ground","from":[0,0],"to":[7,3],"tile":"road"}` | cells in a row that touch by their sides, so a road has no gaps |
| `{"do":"box","layer":"ground","from":[0,0],"to":[3,3],"tile":"grass","outline":false}` | |
| `{"do":"fill","layer":"ground","at":[0,0],"tile":"water","everywhere":false}` | touching cells with the same tile; four neighbours |
| `{"do":"height","cells":[[3,2]],"by":1}`, or `"to":2` | 0 to 35 |
| `{"do":"level","from":[0,0],"to":[4,4]}` | makes all of it as high as the first cell |
| `{"do":"clear","layer":"things","from":[0,0],"to":[4,4]}` | |
| `{"do":"resize","size":[12,8],"at":[2,0]}` | where the old map goes in the new one; what falls outside is lost |
| `{"do":"add_layer","name":"Roofs"}`, `remove_layer`, `rename_layer`, `move_layer`, `layer_flags` | as in scenes |
| `{"do":"set_view","kind":"square","size":[32,32],"up":8}` | |
| `{"do":"rename_tile","from":"grass","to":"meadow"}` | in all legends |

## Rules the editor keeps

- A tile not in a layer's legend gets its `letter` from the tile set, or the next free character: letters first, then digits, then other printable ones. Legend entries that are no longer used stay until the file is saved.
- **Wide tiles:** painting one clears, in its layer, every tile whose cells it touches. Clearing any cell of a wide tile takes the whole tile. A wide tile that would stick out of the map is refused: "The house is 3 by 2 and does not fit here."
- In a stroke with a wide tile, the next one is put only where it does not touch the one before.
- Locked and hidden layers refuse, in the words of scenes.
- A cell change outside the map is ignored, not an error: pointers go outside all the time.
- **Undo:** a step keeps only the changed cells: layer, box and the cells before and after, run-length packed; other changes keep the small part they touch. 500 steps, 16 MB at most.

## Tests

In `crates/strobe-map/tests/edit.rs`:

1. Each change, then undo: the map is as before. Then redo.
2. A wide tile over parts of two others removes both, and undo brings both back.
3. Fill on 1024 by 1024 takes under 100 ms in a release build and does not use recursion.
4. A line between any two cells of a 12 by 12 map is joined by sides.
5. 5,000 random changes on a small map: every one gives a map that `from_value` takes, and undoing all gives the first map.
6. Without the feature, `cargo tree -p strobe-map` shows only `serde`, `serde_json` and `strobe-table`, and theirs.

(Stamp/copy and limit tests are in 916.)

## Left out

Stamps, object changes and limits (916), the pointer and window (930–933), edges (935), drawing (920).

Done when: `cargo test -q -p strobe-map --all-features`
