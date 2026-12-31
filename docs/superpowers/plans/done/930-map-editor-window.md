# Map editor engine state and commands
<!-- dangle: depends=916,074 -->

Carries out "The map editor" of `docs/design/maps.md` in `strobe-core`, with no window.

This is part 1 of the old plan 930. The native view is 931, the page is 932, extras are 933. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/edit.rs`, `crates/strobe-core/src/editor.rs` (`Scenes`, stamps, `refresh`), `crates/strobe-core/src/maps.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 130 is not landed in this chain.** Use the scene editor's `look` command handling in `crates/strobe-core/src/editor.rs` as the form for `look`, and keep map zoom/pan working as 922 already does. Do not wait for 130.

## Goal

Give `strobe-core` an open map file and the commands the window will send: editing tools, pointer mapping, selection, view state, saving with comments kept, and conflict detection.

## Files

- `crates/strobe-core/src/maps.rs` — `MapFile`: a `MapEditor` with its file, stamp, view and pointer; `Maps`: all that are open
- `crates/strobe-core/tests/maps.rs` — tests of it
- `crates/strobe-core/src/lib.rs` — exports

## Commands

`MapFile::run(command) -> state` takes every `Change` of `strobe-map` (915–916) and also:

| Command | Does |
|---|---|
| `{"do":"tool","tool":"pencil"}` | `pencil box line fill eraser pick select height stamp object pan` |
| `{"do":"hold","tile":"water"}` | the tile in hand |
| `{"do":"pointer","phase":"down","x":..,"y":..,"w":..,"h":..,"shift":false,"alt":false}` | in view points, as for scenes; `hover` is a phase too |
| `{"do":"look",…}` | the same forms the scene editor accepts |
| `{"do":"copy"}`, `cut`, `paste`, `turn`, `flip`, `delete` | the selected area, or the stamp in hand |
| `{"do":"show","grid":true,"overlay":"walk"}` | what is drawn over the map; overlays are those of 922 |
| `undo`, `redo`, `save`, `reload`, `overwrite` | as for scenes |

A drag is `begin`, many changes, `end`: one undo step. Between two pointer places, fill the cells in between, or a fast stroke has holes.

## Which tile the pointer means

- With pencil, box, line, fill and eraser on a layer of flat tiles: `strobe_map::tile_at`, which knows heights and slopes.
- During a drag of box or line, the height of the first cell is kept: use `to_ground` at that height. Otherwise the box jumps when the pointer passes a hill.
- With Pick, Eraser and Object: first the tall things, front to back, by whether the pixel of the picture under the pointer is more than a quarter opaque; then the ground.
- Below the map's edge: nothing.

## State and saving

- The state has the map's name, size, view, layers (id, name, hidden, locked, count), the current layer, the tool, the tile in hand, the selection, the cell under the pointer with its height and tiles, what is selected, `canUndo`, `canRedo`, `dirty`, `conflict`, `revision`, `zoom`. **Not the rows:** a state must stay under 20 kB on the largest map.
- Saving goes through `map_text` of 910 with the text as it was, so comments of people and agents stay, and only the layers that changed are written anew.
- An outside change of the file with nothing unsaved is taken in. With unsaved work it sets `conflict`; `overwrite` replaces the file and `reload` reads it.
- The open map takes in changes from outside as one undo step (933 uses this for an agent's change).

## Tests

In `crates/strobe-core/tests/maps.rs`:

1. A stroke over ten cells is one undo step; the pointer on a hill of 3 steps picks the hill's cell, not the one behind; a box drag over a hill stays level; an outside change with nothing unsaved is taken in, and with unsaved work is a conflict.
2. The state of a 1024 by 1024 map is under 20 kB, and a pencil move takes under 4 ms in a release build (print the time).
3. `save` keeps comments in the existing file; `reload` and `overwrite` behave as above.
4. `copy`, `cut`, `paste`, `turn`, `flip`, `delete` each undo cleanly.

## Left out

Native view and page state (931), map page UI (932), new map/stamps UI/Play/notes (933), objects and kinds UI (940–945).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test maps`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
