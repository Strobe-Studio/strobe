---
name: maps
description: Use when making or changing a map made of tiles (levels/*.map.yaml) or a tile set (levels/*.tiles.csv) of a Strobe project - ground, heights, trees and houses, start places, traps, goals.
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

## Changing one

1. Read the file just before you change it, and change only what you were asked to. Comments stay.
2. For another tile, add it to the tile set and to the legend of the layer, then use its character.
3. Count the characters of each row you changed, then run `strobe check`. It also finds tiles that are not in the tile set, missing files, objects outside the map, links to nothing, and two tiles on one cell.
4. Look at it: `strobe map picture levels/hill.map.yaml`. The columns and rows stand along the edges, and places and tiles without pictures are seen too.
   - `--area 2,1,6,4` shows only the cells from column 2, row 1 to column 6, row 4.
   - `--show walk` colors the cells by that column of the tile set, and `--show heights` by their height. `--hide things` leaves out a layer.
   - `strobe picture` of a scene that shows the map shows what the game shows.
