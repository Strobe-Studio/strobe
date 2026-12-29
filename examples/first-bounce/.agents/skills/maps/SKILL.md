---
name: maps
description: Use when making or changing a map made of tiles (levels/*.map.yaml) or a tile set (levels/*.tiles.csv) of a Strobe project - ground, heights, trees and houses, start places, traps, goals - and when game code asks a map, puts clips on it, lets them walk, finds a way or colors tiles.
---

# Maps

A map is text: rows of characters, with a legend that says which tile each character is. Its tiles are listed in a tile set, a table. Both lie in `levels/`. The same map can be seen square or isometric.

This is `levels/hill.map.yaml`:

```yaml
strobe: 1
name: Hill
size: [8, 5]
view: {kind: iso, size: [64, 32], up: 16}
tiles: levels/meadow.tiles.csv
heights: |
  00000000
  00011100
  00012100
  00011100
  00000000
layers:
  ground:
    name: Ground
    legend: {g: grass, w: water, r: road}
    rows: |
      ggggggww
      ggggggww
      rrrrgggw
      gggrgggg
      gggrgggg
  things:
    name: Things
    legend: {t: tree, H: house, k: rock}
    rows: |
      t.......
      ....t...
      ........
      H......k
objects:
  start: {clip: library/Hero.clip.yaml, at: [1, 2]}
  coin-1: {clip: library/Coin.clip.yaml, at: [4.5, 1.5], set: {worth: 5}}
  way-in: {kind: start, at: [3, 3], data: {side: player, order: 1}}
  trap: {kind: danger, at: [5, 2], covers: [2, 1], data: {damage: 10, stops: "@coin-1"}}
  way-in-2: {kind: start, at: [6, 4], data: {side: enemy, order: 1}}
```

And this is `levels/meadow.tiles.csv`:

```csv
tile,letter,show,covers,high,slope,set,walk,cost
grass,g,library/tiles/grass.svg,,,,,yes,1
water,w,library/tiles/Water.clip.yaml,,,,tone=#4aa8d8,no,
road,r,library/tiles/road.svg,,,,,yes,0.5
ramp-north,n,library/tiles/ramp-north.svg,,,north,,yes,2
tree,t,library/tiles/tree.svg,,3,,,no,
house,H,library/tiles/house.svg,3x2,4,,,no,
rock,k,,,1,,,no,
```

## Rows and columns

- **One character is one cell.** The first row is row 0 and the first character is column 0. The character in column 3 of row 2 is the cell `[3, 2]`: always the column first.
- `size` is columns, then rows. **Count the characters in a row before you save, then run `strobe check`:** it names the row and by how much it is wrong. All rows of all layers, and of `heights`, lie over each other: the same place in each is the same cell.
- **A dot is an empty cell.** Never use spaces for that. A row may be shorter than the map, and rows may be missing at the end: the rest is empty. Longer is an error.
- **North is up in the rows.** On an isometric screen north is up and to the right, east down and to the right, and cell `[0, 0]` is at the top.

## The map

| Field | Meaning |
|---|---|
| `view` | `kind` is `square` or `iso`. `size` is the width and height of one tile on the screen, `up` is how far one height is up. Changing it changes nothing else. |
| `tiles` | The tile set. |
| `heights` | One character for each cell: `0` to `9`, then `a` (10) to `z` (35). Left out: all 0. |
| `layers` | By their id. The first is at the bottom. |
| `legend` | One character each, to the name of a tile. Any letter or digit works. Signs such as `#` need quotes, and a dot, a space, quotes and a backslash cannot be used. |
| `hidden`, `locked` | `true` or left out, on a layer. |
| `objects` | By their id, see below. |
| `data` | Names with values for the game's own use: text, numbers, `true` or `false`. |

A tile that covers more than one cell stands in the rows **once, at its first cell**: the smallest column and row. The house above covers 3 by 2 cells, from `[0, 3]` to `[2, 4]`. Leave its other cells empty in that layer.

## Objects and places

An object with a `clip` is a clip on the map. Without one it is a **place**: where somebody starts, a trap, a goal. A place is never seen in the game. **Start places and goals are places among the objects.** Do not make them letters in the rows or numbers in `data`.

| Field | Meaning |
|---|---|
| `at` | Column and row. `[1, 2]` is the middle of that cell, and `[4.5, 1.5]` the corner between four. |
| `kind` | A word for what it is, such as `start`. Game code finds things by it. |
| `name` | What code calls it. Left out, the id is. |
| `covers` | Columns and rows it takes, from the cell at `at` to the right and down. |
| `high` | Steps above the ground. |
| `set` | The settings of its clip, as on an instance in a scene. |
| `data` | As on the map. `"@coin-1"` is a **link** to the object with that id. Text that begins with `@` is written `"@@..."`. |

### What a kind looks like in the editor

A place has nothing to show, so the editor puts a flag there, with its name. `levels/kinds.yaml` says it better:

```yaml
strobe: 1
kinds:
  start:
    stand_in: {clip: library/Hero.clip.yaml}
    color: "#22c55e"
  danger:
    color: "#ef4444"
```

- `stand_in`: a clip that stands there see-through. `set` beside `clip` holds settings for it. `color`: the color of the flag of a kind without one.
- Only the editor and `strobe map picture` show these. In a scene and in the game a place is never seen.

## The tile set

Only `tile` has to be there. An empty cell means not set.

| Column | Meaning |
|---|---|
| `tile` | Its name: letters, digits and dashes. |
| `letter` | The character for it in a new map. |
| `show` | A clip, a `.png` or an `.svg` from the library. |
| `covers` | Columns by rows, such as `3x2`. Empty: one cell. |
| `high` | How many steps tall it is. Empty: flat. |
| `slope` | `north`, `east`, `south` or `west`: the side that is one step higher. |
| `set` | Settings for a clip in `show`: `look=water; tone=#336699`. So many tiles can come from one clip. |
| `dx`, `dy` | Moves the picture, in scene units. |

Every other column is the game's own, such as `walk` and `cost` here. `yes` and `no` become true and false.

## Showing it in a scene

A map is seen through a shape of kind `map`, in a scene or a clip:

`{id: shape-1, kind: map, name: map, x: 0, y: 0, w: 1280, h: 720, src: levels/hill.map.yaml, look: [4, 2], zoom: 1.5}`

- The box is a window onto the map and cuts off the rest. It has no `fill`, `stroke` or `inside`: put a `rect` behind it for a background. `opacity`, `blend` and `tint` work on all of it.
- `look`: the column and row in the middle of the box. `zoom`: 1 shows tiles at their own size. Left out: the middle of the map, and 1.
- **Between two keys with a `tween`, `look` and `zoom` move along**, so a camera move over a map needs only two keys.
- What is in front is worked out from columns, rows and heights. The order of the objects does not matter.

How tiles have to be drawn:

- A tile's picture is shown at its own size. Its lower middle stands on the front corner of its cells in an `iso` view, and on the middle of their lower edge in a `square` one. `dx` and `dy` move it from there.
- So a flat `iso` tile for a `size` of `[64, 32]` is a diamond of 64 by 32 that touches all four edges of its picture. Leave no margin, or gaps show.
- **Give everything that stands up a `high`**, such as trees and houses. Without it a tile counts as ground, and whoever stands on its cell is drawn over it.
- A cell that is higher than the one before it shows its side, in a darker color of its lowest tile. For drawn sides add two tiles to the set, `grass-side-left` and `grass-side-right` for `grass`. They are repeated for each step and placed like any tile. A `square` view uses only the left one.
- An object with a `clip` stands with its lower middle on its place. With `covers` it stands on those cells as a tile does.
- Clips as tiles play in step with each other, so water moves as one.
- **A tile needs no picture yet.** Leave `show` empty, as for `rock` above, or name a file that comes later. The editor shows a plain cell with the first letters of its name, or a box as high as `high`. A game shows nothing.

## In game code

A scene that shows a map with `name: ground` has it as `this.ground`. **Count in columns and rows, never in x and y:** then the same code is right for a square and an isometric map. Here one presses a tile in the hero's row, and it goes there.

`scenes/hill.ts`:

```ts
import { Scene, pointer } from "strobe";

export default class Hill extends Scene<"hill"> {
  update() {
    const m = this.ground, hero = m.start;           // the object with the id start
    const to = pointer.hit && m.toTile(pointer.x, pointer.y);
    if (!to || to.row !== Math.round(hero.row)) return;
    const way = [];
    let col = Math.round(hero.col);
    do way.push([(col += Math.sign(to.col - col)), to.row]); while (col !== to.col);
    if (way.every(([col, row]) => m.is("walk", col, row))) hero.walk(m, way, { speed: 3 });
  }
}
```

| | |
|---|---|
| The map | `cols` `rows` `name` `data` |
| A tile | `tile(col, row, layer?)` its name, `about(col, row, layer?)` its row in the tile set, `is("walk", col, row)`, `height(col, row)`, `find("water")` all cells with it. Without a layer the top tile counts, a wide one on each cell it covers. |
| Objects | `m.start` by name, `m.object("coin-1")` by name or id, `m.objects("Coin")` by clip, `m.places("start")` those without a clip: `{ id, name, kind, col, row, covers, data }` |
| On the screen | `toScene(col, row, high?)` gives `{ x, y }`; `toTile(x, y)` gives the `{ col, row }` that one sees there, `toPlace(x, y)` the same with fractions |
| A way | `path([1, 2], [6, 0])` gives the cells to walk, without the start, or `null` |
| What is reached | `reach([1, 2], { steps: 5 })` gives an area: `cells` without the start, `has(col, row)`, `cost(col, row)`, `way(col, row)` |
| What is seen | `sees([1, 2], [6, 4])` |
| Colors | `mark("walk", cells, { color: "#3b82f6", alpha: 0.4 })`, `mark("walk", null)` takes them away, `mark(null)` all |
| Who stands on it | `m.add("Coin", { col, row })`, `m.stand(this.hero, col, row)` for a clip of the scene, `m.leave(clip)` |

Outside of the map the answer is `null` or `false`.

A clip on a map has `col`, `row`, `high` (steps above the ground), `facing` and `walking`. Set `col` and `row` to move it; `x` and `y` follow and cannot be set. The map puts it in front or behind by itself.

- `hero.walk(m, way, { speed: 3 })` goes along a list of cells `[[2, 2], [3, 2]]`, three tiles in a second. `await` gives `true` when it got there and `false` when another walk or `halt()` ended it. `halt()` stops on the next tile, `halt(true)` now.
- `onStep(col, row)` is called on the middle of each tile and `onArrive()` at the end; `on("step", …)` and `on("arrive", …)` as well.
- `facing` is `"south"` at first, then where it goes: `north`, `east` and so on, and `north-east` for a step across. ``this.play(`walk-${this.facing}`)`` chooses a label.

**A door** is an object with a clip. Its `data` comes to `start`:

`door1: {clip: library/Door.clip.yaml, at: [3, 2], data: {locked: true}}`

`library/Door.ts`:

```ts
import { Clip } from "strobe";

export default class Door extends Clip<"Door"> {
  locked = false;
  start(data: { locked: boolean }) { this.locked = data.locked; }
  open() { if (!this.locked) this.play("open", { once: true }); }
}
```

The scene opens it with `this.ground.door1.open()`.

### Ways, sight and colored tiles

- **The usual rule for a step:** the column `walk` is not `no`, the heights differ by at most 1 or a slope lies between, and it costs what the column `cost` says, 1 when empty. `corners: true` allows steps across. `avoid: [[3, 2]]` blocks cells.
- **Your own rule** takes its place, for `path` and `reach`: `rule: (to, from) => number | false`, both cells as `[col, row]`. `m.step(to, from)` is the usual one, to build on. A rule only answers and cannot change the map.
- `path` with `near: true` goes to the nearest cell when there is no way, and `most: 5000` limits how many cells it looks at.
- `steps` of `reach` is the most that a way may cost in all. The area stays as it was when you asked: ask again after somebody moved. Only the last 64 are kept.
- **Sight** is the straight line between two cells, the same both ways. A cell blocks it when its ground and the `high` of its tile are above the line; eyes are 1 step above their ground. A column `sight` in the tile set says `no` for smoke and `yes` for a window. `blocks: (col, row, line) => boolean` is a rule of your own, and `m.hides(col, row, line)` the usual one. How far one sees is up to you: compare the distance first.
- **Marks** lie on the ground under all that stands. They are only to be looked at, at most 16 names on a map. The same name again replaces its cells. `strobe play` lists them with how many cells each has.

A turn of a tactics game: press a unit, see where it can go in blue and whom it can hit in red, press a tile, and it walks.

`scenes/battle.ts`:

```ts
import { Scene, pointer } from "strobe";

export default class Battle extends Scene<"battle"> {
  units = []; picked = null; area = null;
  start() {
    const m = this.ground;
    for (const { id, col, row, data } of m.places("start")) {
      const unit = m.add("Hero", { col, row, name: id });
      this.units.push({ unit, side: data.side });
      if (data.side === "player") unit.on("press", () => this.pick(unit));
    }
    m.on("press", () => {
      const to = m.toTile(pointer.x, pointer.y), way = to && this.area?.way(to.col, to.row);
      if (way && !this.who(to.col, to.row)) this.picked.walk(m, way, { speed: 4 });
      m.mark(this.area = null);
    });
  }
  who(col, row) { return this.units.find(({ unit }) => unit.col === col && unit.row === row); }
  pick(unit) {
    const m = this.ground, at = [unit.col, unit.row], foes = this.units.filter((u) => u.side === "enemy").map((u) => [u.unit.col, u.unit.row]);
    [this.picked, this.area] = [unit, m.reach(at, { steps: 3, avoid: foes })];
    m.mark("walk", this.area.cells.filter((c) => !this.who(...c)), { color: "#3b82f6", alpha: 0.5 });
    m.mark("hit", foes.filter(([c, r]) => Math.hypot(c - at[0], r - at[1]) <= 4 && m.sees(at, [c, r])), { color: "#ef4444", alpha: 0.6 });
  }
}
```

One may pass a friend but not stop there: the area has that cell, and `who` leaves it out of the marks and the walk.

## Changing one

1. Read the file just before you change it, and change only what you were asked to. Comments stay.
2. For another tile, add it to the tile set and to the legend of the layer, then use its character.
3. Count the characters of each row you changed, then run `strobe check`. It also finds tiles that are not in the tile set, missing files, objects outside the map, links to nothing, and two tiles on one cell.
4. Look at it: `strobe map picture levels/hill.map.yaml`. The columns and rows stand along the edges, and places and tiles without pictures are seen too.
   - `--area 2,1,6,4` shows only the cells from column 2, row 1 to column 6, row 4.
   - `--show walk` colors the cells by that column of the tile set, and `--show heights` by their height. `--hide things` leaves out a layer.
   - `strobe picture` of a scene that shows the map shows what the game shows.
