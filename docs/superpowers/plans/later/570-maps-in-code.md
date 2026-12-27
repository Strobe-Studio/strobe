# Maps in game code: asking, finding a way, seeing, marking, walking
<!-- dangle: depends=565,940 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md` and all of `crates/strobe-map/src`.

## Goal

Game code asks a map about its tiles, turns places on the map into places on the screen and back, finds a path, tells what can be reached and seen, colours tiles for a while, and moves characters over it, sorted in front of and behind things. Square and isometric with the same code.

Files: `crates/strobe-game/Cargo.toml` (`strobe-map`, without `edit`), new `src/maps.rs`, `src/world.rs`, `src/host.rs`, `js/strobe.js`, new `tests/maps.rs`; new `crates/strobe-map/src/path.rs`, `src/sight.rs` (neither behind `edit`; `reach.rs` is there from 915); `crates/strobe-code/src/types.rs`, `types/strobe.d.ts`; the template's `maps` and `game-code` skills.

## Getting a map

- `this.scene.ground`: a shape of kind `map` with a name (920). It is a node in `World` like a clip, with `x y w h alpha visible`, and these calls. In the types: `MapInstance`.
- `map("cave")` reads `levels/cave.map.json` without showing it. Each call gives a new one that shares nothing.
- `this.scene.ground.show("cave")` shows another map in its place; also `show(m)` for one from `map(…)`. Its objects are made anew.

## Asking

Cells are `col, row`, or `[col, row]` where a list is given or answered. Outside the map: `null` or `false`, never an error, since games look past the edge all the time. `NaN` is an error.

| | |
|---|---|
| `m.cols`, `m.rows`, `m.name`, `m.data` | |
| `m.tile(col, row, layer?)` | the name; without a layer the top one that has something |
| `m.about(col, row, layer?)` | the tile set's row: `{ tile: "water", walk: false, cost: 1, … }`, frozen |
| `m.is("walk", col, row)` | that column of the top tile is true. A wide tile counts on every cell it covers |
| `m.height(col, row)` | the ground there; with fractions on slopes (`strobe_map::ground`) |
| `m.find("water")` | all cells with it |
| `m.objects(name?)` | clips the map's objects made, by clip name; `m.object("start")` by `name` or `id`. Where the object has no clip on the stage (`map(…)`), plain data: `{ id, clip, at, set, data }` |
| `m.change(col, row, "grass", layer?)` | changes the shown map for this game: a wall that falls. Not saved, no undo. One setter in `strobe-map` outside the feature `edit`, with the rule for wide tiles; the rest of `edit` stays out of games |

The names of columns are typed from the tile set, tile names as a union, layers too.

## Places

- `m.toScene(col, row, high?)` gives `{ x, y }` in the scene, on the ground there unless `high` is given, with `look` and `zoom` counted in.
- `m.toTile(x, y)` gives `{ col, row }`, whole numbers, the tile one sees at that point (`tile_at`, with heights and slopes), or `null`. `m.toPlace(x, y)` gives fractions at ground height.
- `m.look(col, row, { zoom, time })` moves the view; `m.follow(hero, { edge: 0.3 })` keeps the hero in the middle part, and never shows outside the map unless it is smaller than its box.

## Things on the map

**Objects become clips.** When a scene shows a map, each object of the file becomes an instance inside the map's node, with its `set`, its `name` and the class of its clip. `start(data)` gets the object's `data`. So `this.scene.ground.door1.open()` works; in `project.d.ts` their names are the map's (only when the scene names one map).

A clip on a map has more: `col`, `row` (with fractions), `high` (steps above the ground, 0). Setting them moves it; `x` and `y` follow and can be read; setting `x` or `y` on it is an error: "The hero stands on a map. Set col and row." Others join with `m.stand(clip, col, row)` or `m.add("Coin", { col, row })`, and leave with `m.leave(clip)`, keeping their place in the scene.

`World` hands them to the painter as `Placed` (920), whose `order` sorts them with the tiles. Do not sort here. `covers` from the clip's `data.covers`, else 0.6 by 0.6.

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

`reach` of 915, nothing of its own. `steps` is the most a way may cost in all: with costs of 1 that is the number of steps. It must be given. The answer is a picture of that moment and does not follow the map. It stays in Rust until asked, so `has` for every pointer move is cheap; at most 64 are kept for a scene, the oldest go, and an old one says "Ask the map again: this answer is too old."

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

Above the ground, below all that stands on it; drawn by 920's `Mark`. A name has one set: marking again replaces it, in its old place in the order. Names marked later lie on top. Without a look: white, 0.35. They stay until taken away, until `show` brings another map, or the scene ends; `m.mark(null)` takes all away. They are for looking at only: `tile`, `is` and `path` do not see them, saving a game (545) leaves them out. On a map that is not shown it is an error: "Show the map first." At most 16 names. `strobe play` lists the names with how many cells each has.

## Walking

`hero.walk(m, way, { speed: 3 })`: tiles in a second, along the list, over slopes, from the middle of one tile to the next, a new path from wherever it stands. Then `onArrive()` and `on("arrive")`; it also gives a promise, so `await hero.walk(m, way)` works by the rules of 522. `hero.walking`, `hero.halt()`: stops at the next middle; `halt(true)` at once. It sets `hero.facing`: `"north" "east" "south" "west"` and, with `corners`, `"north-east"` and so on, as a value to choose a label with: `onStep(col, row)` tells each new tile. Moves in step 3, before `update`.

`hero.move(dx, dy)` on a map counts in tiles and stops at tiles that cannot be walked, by a box of `covers`; with sliding along (the way of 540, with cells as walls). `m.free(col, row)`: can be walked and no clip that has `data.blocks` stands there.

## Tests

- Example map: every call of the tables, also outside.
- `toTile(toScene(…))` for all cells of a map with heights, zoomed and looked at elsewhere, for both views.
- `path` against `reach` for 500 random maps: the same cost, also with a rule that blocks and one with costs of its own.
- `reach`: with `steps`, `avoid`, a rule that throws, a rule that gives `NaN`; every `way` can be walked and costs what `cost` says; the 65th answer.
- `sees`: 2,000 random pairs give the same both ways; a wall between; past a corner; over a low wall from a hill, and not from below; `sight` yes and no; a rule of the game.
- `mark`: replaced, taken away, gone after `show`; a picture in both views with a character standing on a marked cell. Look at it. No way; near; corners; slopes; a goal in the water.
- Walk: tiles in the right order, the time by `speed`, arrive once; a new path halfway; the hero removed on the way.
- The same game on a square and an isometric view of one map: equal `col` and `row` at every step.
- The drawing order: the hero behind and in front of a 3 by 2 house, with `strobe play` and a `picture`. Look at it.
- Types: `m.is("wlak", 1, 1)` is an error.
- A game without maps: how much did `strobe.wasm` and `strobe-text.wasm` grow? Write it down. More than 20 KB: find out why. Over a limit in `size.json`: stop and say by how much.

## The guides

In `maps`: a hero that goes where one presses, in 12 lines; a door; a camera; a turn of a tactics game in 25 lines: press a unit, see where it can go in blue and whom it can hit in red, press a tile, it walks. In `game-code`: "On a map, count in columns and rows."

## Left out

Changing maps with undo or saving them from a game; more maps in one scene that share a hero; six-cornered tiles; an edge around marked tiles; fog over what nobody sees (`sees` and `mark` can do a simple one).

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-game --features strobe-game/quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
