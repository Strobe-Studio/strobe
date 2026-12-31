# Changing a map: stamps, objects and limits
<!-- dangle: depends=915 -->

This is part 2 of the old plan 915. Core cell edits and undo are 915. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `src/shapes.rs`, `src/reach.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Add stamps, object changes and map limits to the map editor, and re-export reachability so later plans have one source of truth.

## Files

- `crates/strobe-map/src/edit.rs` — stamps and object changes
- `crates/strobe-map/src/shapes.rs` — turning and flipping cells if it belongs there
- new `crates/strobe-map/src/check.rs` — limits/problems and re-exports
- new `crates/strobe-map/tests/stamps.rs` (or extend `tests/edit.rs`)

## Stamps

`{ "size": [3, 2], "layers": { "ground": ["ggg", "g.g"] }, "legend": { "g": "grass" }, "heights": ["111","111"], "objects": [] }`

```rust
pub fn copy(&self, area: Cells, layers: &[&str]) -> Stamp;
```

- Empty cells in a stamp leave what is there; `"empty": true` clears instead.
- Heights come along only if the stamp has them.
- `turn()` and `flip()` turn it by quarters; tiles with a `slope` take the tile whose name ends in the turned direction (`ramp-north` to `ramp-east`) when there is one.
- Commands: `{"do":"stamp","stamp":{…},"at":[2,2]}`. Also `{"do":"add_object","object":{…}}`, `change_object` (takes `id` and any fields), `remove_object` (object fields are the ones in the map format).

## Limits

```rust
pub struct Limits { pub size: [u32; 2], pub tiles: Option<Vec<String>>, pub layers: Option<Vec<String>>, pub objects: Option<Vec<(String, u32, u32)>> } // clip, at least, at most
pub fn problems(map: &Map, tiles: &TileSet, limits: &Limits) -> Vec<Problem>;     // Problem { at: Option<[i32; 2]>, says }
```

The editor refuses what a limit forbids; `problems` says what is still missing ("The map needs one start.").

`reach.rs` is there since 912, outside the feature `edit`. `check.rs` gives `reach` and `can_walk` on (`pub use`), so 950 and 990 find them there. Nobody writes a second.

## Tests

In `crates/strobe-map/tests/stamps.rs` (plus `tests/edit.rs` if clearer):

- `copy`, `turn` four times, `stamp`: nothing changed.
- Turning/flipping a slope tile chooses the turned slope tile when one exists.
- Empty cells leave existing cells; `empty: true` clears them.
- Object add, change and remove each undo and redo cleanly.
- Limits: a map breaking size/tile/layer/object limits is refused; `problems` reports a missing required object with its message.

## Left out

The pointer and window (930–933), edges (935), drawing (920).

Done when: `cargo test -q -p strobe-map --all-features`
