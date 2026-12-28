# Maps in game code: asking, places, standing and walking
<!-- dangle: depends=922 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, all of `crates/strobe-map/src`, `Placed` in `strobe-player` (920).

## Goal

Game code asks a map about its tiles, turns places on the map into places on the screen and back, and puts characters on it that walk from tile to tile, sorted in front of and behind things. Square and isometric with the same code. After this one can press a tile and a character walks there.

Files: `crates/strobe-game/Cargo.toml` (`strobe-map`, without `edit`), new `src/maps.rs`, `src/world.rs`, `src/host.rs`, `js/strobe.js`, new `tests/maps.rs`; the template's `maps` and `game-code` skills.

## Getting a map

`this.scene.ground`: a shape of kind `map` with a name (920). It is a node in `World` like a clip, with `x y w h alpha visible`, and the calls below.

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
| `m.objects(name?)` | clips the map's objects made, by clip name; `m.object("gate-1")` by `name` or `id` |
| `m.places(kind?)` | objects without a clip, as frozen plain data in the file's order: `{ id, name, kind, col, row, covers, data }`, such as every `start` |

## Places

- `m.toScene(col, row, high?)` gives `{ x, y }` in the scene, on the ground there unless `high` is given, with `look` and `zoom` counted in.
- `m.toTile(x, y)` gives `{ col, row }`, whole numbers, the tile one sees at that point (`tile_at`, with heights and slopes), or `null`. `m.toPlace(x, y)` gives fractions at ground height.

## Things on the map

**Objects become clips.** The map is taken as its file has it, in one function of its own: 942 comes later and makes that function fill in what `levels/kinds.yaml` says. Until then an object's `kind` is only a word. When a scene shows a map, each object with a clip becomes an instance inside the map's node, with its `set`, its `name` and the class of its clip. `start(data)` gets the object's `data`. So `this.scene.ground.door1.open()` works.

A clip on a map has more: `col`, `row` (with fractions), `high` (steps above the ground, 0). Setting them moves it; `x` and `y` follow and can be read; setting `x` or `y` on it is an error: "The hero stands on a map. Set col and row." Others join with `m.stand(clip, col, row)` or `m.add("Coin", { col, row })`, and leave with `m.leave(clip)`, keeping their place in the scene.

`World` hands them to the painter as `Placed` (920), whose `order` sorts them with the tiles. Do not sort here. `covers` from the clip's `data.covers`, else 0.6 by 0.6.

## Walking

`hero.walk(m, way, { speed: 3 })`: tiles in a second, along the list, over slopes, from the middle of one tile to the next, a new path from wherever it stands. Then `onArrive()` and `on("arrive")`; it also gives a promise, so `await hero.walk(m, way)` works by the rules of 522. `hero.walking`, `hero.halt()`: stops at the next middle; `halt(true)` at once. It sets `hero.facing`: `"north" "east" "south" "west"` and, with `corners`, `"north-east"` and so on, as a value to choose a label with: `onStep(col, row)` tells each new tile. Moves in step 3, before `update`.

## Tests

- Example map: every call of the tables, also outside.
- `toTile(toScene(…))` for all cells of a map with heights, zoomed and looked at elsewhere, for both views.
- Walk: tiles in the right order, the time by `speed`, arrive once, also with `await`; a new way halfway; the hero removed on the way.
- The same game on a square and an isometric view of one map: equal `col` and `row` at every step.
- The drawing order: the hero behind and in front of a 3 by 2 house, with `strobe play` and a `picture`. Look at it.
- A button on a character that stands on the map (505): the press reaches it, also when the map is zoomed.
- In the Play tab: press a tile, the character walks along a row of cells to it. A picture.
- A game without maps: `World` is as fast as before.

## The guides

In `maps`: a hero that goes along a list of cells, in 12 lines; a door. In `game-code`: "On a map, count in columns and rows."

## Left out

Finding a way, reach, sight, coloured tiles (572); other maps by code, changing tiles, moving the view, `move` on a map, types (574).

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
