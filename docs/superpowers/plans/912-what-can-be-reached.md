# What can be reached on a map
<!-- dangle: depends=910 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, `crates/strobe-map/src/`.

## Goal

`strobe-map` tells which cells can be reached from one, what it costs, and the cheapest way there. Games ask this (572), and so do the map editor's checks (915, 950, 990). They all use this one.

Files: new `crates/strobe-map/src/reach.rs`, `tests/reach.rs`; `src/lib.rs`.

## reach.rs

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

## Tests

- On the example the start reaches the road's end, not across the water. With `most` 3 and costs of 0.5, 1 and 2: the right cells, costs and ways, compared with a slow search on 300 random maps. A rule that blocks one cell more. The start alone when all is blocked.
- `corners`: across, but not between two blocked cells. Slopes and steps of height.
- 1024 by 1024 with no limit ends without recursion; print the time.

## Left out

The game's side (570, 572), a way to one goal with a guess (572), changing maps.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
