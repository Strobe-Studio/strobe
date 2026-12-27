# Maps in game code: a way, reach, sight and coloured tiles
<!-- dangle: depends=570 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, `crates/strobe-map/src/reach.rs` (912), `Mark` in `strobe-player` (920).

## Goal

Game code finds a path, asks what can be reached and seen, and colours tiles for a while. With this a turn of a tactics game can be written.

Files: new `crates/strobe-map/src/path.rs`, `src/sight.rs` (neither behind `edit`), `src/lib.rs`; `crates/strobe-game/src/maps.rs`, `src/host.rs`, `js/strobe.js`, `tests/maps.rs`; `crates/strobe-code/src/play.rs` (marks); the template's `maps` skill.

## A path

```ts
const way = m.path([1, 2], [6, 0], { corners: false, near: false, most: 5000, rule: (to, from) => … });
```

`path.rs`: `pub fn path(map, tiles, from, to, how: &How) -> Option<Vec<[i32; 2]>>`. A* with a heap. A step is allowed and costs as in `usual` of `strobe-map`'s `reach.rs` (tile's `walk`, height by at most 1 or a slope, column `cost`); `corners: true` allows steps across, but not between two blocked cells. The cost is the `cost` column, 1 when empty; at least 0.01, or the guess would be wrong: scale it by the smallest cost in the set. Equal ways: always the same one (compare total, then row, then column). `near: true`: if there is none, to the reachable cell nearest to the goal. The answer leaves out the start. `null` when there is none; an empty list when one is there already.

**The game's own rule,** the same for `path` and `reach`: `rule: (to, from) => number | false`, both as `[col, row]`. A number is what the step costs, `false` blocks it. It takes the place of the usual rule; `m.step(to, from)` is the usual one, to build on:

```ts
rule: (to, from) => enemyAt(to) ? false : inSmoke(to) ? 3 : m.step(to, from)
```

It is called from Rust, at most once for each step between two cells in one question, so it is slower; `avoid: [[3,2]]` for the common case. With a rule, `path` searches without a guess (as `reach` does, until the goal), since the smallest cost is not known. An error in the rule ends the question and is told like every other error. `NaN`, below 0 or something else than a number or `false`: "The rule for steps must give a number or false." Changing the map inside a rule is an error.

A map of 256 by 256: under 10 ms in a release build for the longest way. `most` limits the cells looked at.

## What can be reached

```ts
const area = m.reach([2, 3], { steps: 5, corners: false, rule, avoid });
area.cells                 // [[2,2], [3,3], …] without the start
area.has(4, 3)             // false outside
area.cost(4, 3)            // 2.5, or null
hero.walk(m, area.way(4, 3))   // the cheapest way, without the start; null when out of reach
```

`reach` of 912, nothing of its own. `steps` is the most a way may cost in all: with costs of 1 that is the number of steps. It must be given. The answer is a picture of that moment and does not follow the map. It stays in Rust until asked, so `has` for every pointer move is cheap; at most 64 are kept for a scene, the oldest go, and an old one says "Ask the map again: this answer is too old."

A cell one may pass but not stop on (a friend stands there): the rule allows it, and the game leaves it out of `area.cells`.

## What can be seen

`m.sees([2, 3], [7, 5], { blocks })` is true or false. `sight.rs`: `pub fn sees(map, tiles, from, to, blocks: &mut dyn FnMut([i32; 2], f32) -> bool) -> bool`.

- The straight line from the middle of one cell to the middle of the other. Every cell it goes through is asked, but not the two at the ends. Through the very corner between two cells: blocked only when **both** block.
- **The same both ways:** work from the smaller cell (row, then column) to the larger. If I see you, you see me.
- Usual rule: eyes are 1 step above the ground of their cell. A cell blocks when its ground and the `high` of its top tile together are above the line there, or its column `sight` is `no` at any height; `sight` `yes` never blocks by its `high` (a window, a fence).
- The game's own: `blocks: (col, row, line) => boolean` takes its place. `line` is how high the line is there, to compare with `m.height(col, row)`. `m.hides(col, row, line)` is the usual one.
- How far one sees is the game's business: compare the distance first. A goal outside the map is never seen.

## Colouring tiles

```ts
m.mark("walk", area.cells, { color: "#3b82f6", alpha: 0.4 });
m.mark("walk", null);          // away
```

Above the ground, below all that stands on it; drawn by 920's `Mark`. A name has one set: marking again replaces it, in its old place in the order. Names marked later lie on top. Without a look: white, 0.35. They stay until taken away, until the scene ends; `m.mark(null)` takes all away. They are for looking at only: `tile`, `is` and `path` do not see them. At most 16 names. `strobe play` lists the names with how many cells each has.

## Tests

- `path` against `reach` for 500 random maps: the same cost, also with a rule that blocks and one with costs of its own. No way; near; corners; slopes; a goal in the water.
- `reach`: with `steps`, `avoid`, a rule that throws, a rule that gives `NaN`; every `way` can be walked and costs what `cost` says; the 65th answer.
- `sees`: 2,000 random pairs give the same both ways; a wall between; past a corner; over a low wall from a hill, and not from below; `sight` yes and no; a rule of the game.
- `mark`: replaced, taken away; a picture in both views with a character standing on a marked cell. Look at it.
- In the Play tab: press a unit, tiles turn blue, press one, it walks by `area.way`. A picture.

## The guide

In `maps`: a turn of a tactics game in 25 lines: press a unit, see where it can go in blue and whom it can hit in red, press a tile, it walks. A test runs these lines.

## Left out

Six-cornered tiles; an edge around marked tiles; fog over what nobody sees; types, and marks after another map is shown (574).

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-game --features strobe-game/quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
