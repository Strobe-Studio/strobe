# The map editor in the window

<!-- dangle: depends=915,074 -->

Carries out "The map editor" of `docs/design/maps.md`.

**Goal:** a map opens in a tab, and a person can build a level in it: paint, fill, stamp, raise the ground, use layers, undo and save.

**What is there already:** 922 made this page, its view `strobe/map`, `src/map.ts`, `src/map.tsx`, the layers with eyes, the overlays, the stand-ins and following the file. This plan makes it an editor. Where the text below and 922 differ, 922 is right, and nothing is built a second time.

**What may not be there:** this plan was moved ahead of 070 to 190. Look in `done/`. Without 130, looking around works as in 922. Without 100, the pictures of tiles come from the painter of 922, and clips and pictures are dropped from **Files**, not from the Library. Without 132, the key for the grid is free.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `crates/strobe-map/src/edit.rs`, `crates/strobe-player/src/map.rs`, `crates/strobe-core/src/editor.rs` (`Scenes`, `view`, `look`, stamps, `refresh`), `ext/strobe-native/src/stage.rs`, `src/studio.ts`, `src/tabs.ts`, `src/tools.tsx`.

## Files

| File | What |
|---|---|
| `crates/strobe-core/src/maps.rs` | `MapFile`: a `MapEditor` with its file, stamp, view and pointer; `Maps`: all that are open |
| `crates/strobe-core/tests/maps.rs` | tests of it |
| `ext/strobe-native/src/map.rs`, `lib.rs` | the `strobe/map` view and four functions on `Studio` |
| `src/map.ts` | the state |
| `src/map.tsx` | page, tools, properties, tiles |
| `src/pages.tsx`, `src/tools.tsx`, `src/commands.ts`, `src/tabs.ts`, `src/icons.tsx` | joining it in |
| `Map.test.tsx` | the window's test |
| `docs/design/window.md` | a row in the table of views, and the keys |

If plan 610 has landed, pictures work in just this way (`Bitmaps`, `src/pixels.ts`, `front()`): follow it, and share what can be shared. If not, follow how scenes do it.

## The engine's side

`MapFile::run(command) -> state` takes every `Change` of `strobe-map` and also:

| Command | Does |
|---|---|
| `{"do":"tool","tool":"pencil"}` | `pencil box line fill eraser pick select height stamp object pan` |
| `{"do":"hold","tile":"water"}` | the tile in hand |
| `{"do":"pointer","phase":"down","x":..,"y":..,"w":..,"h":..,"shift":false,"alt":false}` | in view points, as for scenes; `hover` is a phase too |
| `{"do":"look",…}` | the same forms as plan 130 gives scenes |
| `{"do":"copy"}`, `cut`, `paste`, `turn`, `flip`, `delete` | the selected area, or the stamp in hand |
| `{"do":"show","grid":true,"overlay":"walk"}` | what is drawn over the map; overlays are those of 922 |
| `undo`, `redo`, `save`, `reload`, `overwrite` | as for scenes |

A drag is `begin`, many changes, `end`: one undo step. Between two pointer places, fill the cells in between, or a fast stroke has holes.

**Which tile the pointer means:**

- With pencil, box, line, fill and eraser on a layer of flat tiles: `strobe_map::tile_at`, which knows heights and slopes.
- During a drag of box or line, the height of the first cell is kept: use `to_ground` at that height. Otherwise the box jumps when the pointer passes a hill.
- With Pick, Eraser and Object: first the tall things, front to back, by whether the pixel of the picture under the pointer is more than a quarter opaque; then the ground.
- Below the map's edge: nothing.

The state has the map's name, size, view, layers (id, name, hidden, locked, count), the current layer, the tool, the tile in hand, the selection, the cell under the pointer with its height and tiles, what is selected, `canUndo`, `canRedo`, `dirty`, `conflict`, `revision`, `zoom`. **Not the rows:** a state must stay under 20 kB on the largest map.

## The view

`strobe/map` draws with the player's `map.rs` on the stage's dark page, then:

- the grid as thin lines on the tops of the cells, following heights, white at 12%; from 8 points a tile upwards;
- the cell under the pointer: its outline on its top at its height, 2 points, in the accent color, and the tile in hand at half strength in its place. For wide tiles all their cells; red when it does not fit;
- the selection as a dashed outline;
- layers in front of the current one at a third of their strength **while a tool is painting under them**;
- the overlay of 922, which follows each stroke while one paints.

## The page

As scenes: the canvas in the middle, tools at the left (only the ones listed), Properties at the right. No timeline. Instead, at the bottom, two parts with the same look as the timeline:

- **Layers,** 220 wide: name, eye, lock, drag to reorder, double press to rename, New layer. As in the timeline's rows.
- **Tiles:** every tile of the set as a picture of 48 by 48 with its name below; a field to search; the one in hand has the accent outline. A press takes it. Pictures come from the same maker as the Library's previews (plan 100). A menu behind a dots button: Open the tile set (opens the table), Add tile (choose clips or pictures from the Library; adds rows with a free letter).

Dropping a clip or picture from the Library on the map adds it to the tile set and takes it in hand.

Properties with nothing selected: **Map** (columns, rows; Resize asks where the old map goes, with nine squares), **View** (Square or Isometric, tile width and height, Step up, presets 64 × 32, 128 × 64, 32 × 16, 32 × 32), **Tile set** (which file). With a selected cell: its tiles by layer, its height, and the tile's columns from the table, to read.

| Key | Tool |
|---|---|
| B | Pencil |
| R | Box; Alt: outline only |
| N | Line |
| G | Fill; Alt: all of this tile |
| E | Eraser |
| I | Pick; also Alt with the pencil. Takes the layer too |
| M | Select area; then Ctrl+C, Ctrl+X, Ctrl+V, Delete |
| U | Height: press raises by one, Alt lowers, a drag makes level with the first cell |
| O | Object (940) |
| H, Z | Pan, Zoom |

Ctrl+V takes the copied area in hand as a **stamp**: it follows the pointer, a press puts it down, again and again, Escape lets go. `,` and `.` turn it, Shift+H flips it. **Save as stamp** in the Edit menu writes `levels/stamps/<name>.stamp.yaml` (the `Stamp` of `strobe-map`); stamps show after the tiles, under a small heading.

`1` to `9` pick a layer. Check every key against `src/commands.ts` and `docs/design/window.md`; keys of the scene are off while a map is in front.

File, New map: a name, columns and rows (32 by 32), square or isometric, and a tile set, or a new one. A new tile set gets two plain tiles, grass and water, drawn as small SVGs in `library/tiles/`, so there is something to paint with at once.

A map in a scene: a double press on it opens the map in a tab. Play in the map's tab opens the scene that uses it and plays; if there are several, the last one opened. **Starting at a tile** needs game code: with one, Play sends `{"start":[col,row]}` of the selected cell with it (see the 500s for how Play takes a start; if there is no such thing, leave it out and say so).

**Saving** goes through `map_text` of 910 with the text as it was, so comments of people and agents stay, and only the layers that changed are written anew.

**Notes** (074): **Note** in the right click menu of a chosen area makes one with `on: {cells}`; its area has a thin yellow outline.

## Tests

1. `tests/maps.rs`: a stroke over ten cells is one undo step; the pointer on a hill of 3 steps picks the hill's cell, not the one behind; a box drag over a hill stays level; an outside change of the file with nothing unsaved is taken in, and with unsaved work is a conflict.
2. The state of a 1024 by 1024 map is under 20 kB, and a pencil move takes under 4 ms in a release build.
3. `Map.test.tsx`: open the example map, pick water, draw three cells, undo, fill, save, and read the file. A screenshot at 1500 by 920 and at 1000 by 640; look at both.
4. The same map turned to square in Properties: the rows in the file are the same.

Run the window test with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Objects (940), kinds (942), paths (944), pictures and groups (946), edges (935), brushes with chance (948), filling by an agent (950), several maps side by side as one world.
