# Grids, guides and rulers
<!-- dangle: depends=130,065 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A scene, clip or board can have a grid (square, isometric or free) and guides, saved with the file and never exported. This plan does the format, drawing them, and the window. Snapping to them is 134 and drawing on planes 136. It carries out "Grids and snapping, while drawing" in `docs/design/maps.md`.

Files: `crates/strobe-player/src/format.rs`; `crates/strobe-core/src/editor.rs`, new `grid.rs`, `lib.rs`, new `tests/grid.rs`; `src/studio.ts`, `src/stage.tsx`, new `src/rulers.tsx`, `src/properties.tsx`, `src/commands.ts`, `src/tabs.ts`, `docs/design/window.md`, new `Grid.test.tsx`; `crates/strobe-core/src/settings.rs` (062); the template's `scenes` skill.

## The format

On `Scene`, after `background`. Both are left out when not used, and `VERSION` stays 1:

```json
"grid": {"kind":"square","size":[32,32],"divide":4}
"grid": {"kind":"iso","size":[64,32],"up":16,"from":[640,40],"color":"#38bdf8"}
"grid": {"kind":"free","angles":[0,60],"gaps":[40,40]}
"guides": {"x":[640],"y":[80,560]}
```

| Field | Meaning |
|---|---|
| `kind` | `square`, `iso` or `free` |
| `size` | `square`: a cell's width and height. `iso`: a tile's width and height on the screen, so its two slanted lines run `[w/2, h/2]` and `[-w/2, h/2]`. 64 by 32 is the 2:1 of tile games. True 30 degrees is a height of `w * 0.57735`, for example 64 by 36.95. |
| `up` | `iso`: how far one step up is, along the upright line. Left out: the tile's height. |
| `angles`, `gaps` | `free`: two directions in degrees (0 is level, clockwise like `rot`) and the distance between lines along the other direction. They differ by at least 5 degrees. |
| `divide` | Finer lines within a cell: 1 to 16. Left out: 1. |
| `from` | A point where lines cross. Left out: `[0,0]`. |
| `color` | Left out: a quiet grey. |

Sizes and gaps from 1 to 4096. The player reads these and does nothing with them: `Painter::scene` and `strobe render` never draw them. The same grid fields will serve tile maps, which have a view of their own (`docs/design/maps.md`); do not build that here.

## Drawing (`grid.rs`)

`pub fn axes(grid: &Grid) -> Vec<(P, P)>` gives for each set of parallel lines the step from a line to the next and the direction it runs in; `iso` has three (the two slanted and the upright one). `Editor::paint` draws, when not playing, over the scene and under the selection:

- Only lines that cross the view. Main lines 1 pixel at 35 % strength, divisions at 15 %.
- When main lines come closer than 6 view points, draw every 2nd, 4th, 8th; never more than 2,000 lines. Divisions show only when they are at least 8 points apart.
- Guides as 1 pixel lines in `#22d3ee`, across the whole view.

Use thin rectangles with `fill`, not `stroke`: they are cheaper.

## Commands

- `{"do":"grid","grid":{...}}` sets it, `null` removes it. `{"do":"guides","x":[...],"y":[...]}` replaces them. Both are undo steps.
- `{"do":"show","grid":true,"guides":true,"rulers":false}`: what is shown. Not in the file and not undoable; the window remembers it for each project the way it does the loop switch (a signal in `src/studio.ts`, saved through `Saved` and `remember()` in `src/tabs.ts`) and sends it for each scene that opens. A scene that gets a grid shows it.

## Named grids and settings

One entry each in `SETTINGS` (`docs/design/settings.md`); the page "Stage and grids", the shell and MCP follow from that.

```yaml
# grids.yaml
use: Isometric 64 x 32          # what a scene gets when a grid is turned on; left out: Square 32
rulers: false
guides: "#22d3ee"               # their color
Pixel 16: { kind: square, size: [16, 16] }
Isometric 64 x 32: { kind: iso, size: [64, 32], up: 16 }
```

- `grids.use`, `grids.rulers`, `grids.guides`, and `grids.*.<field>` with the fields of the table above. `use`, `rulers`, `guides` and `snap` (134) cannot be names. Strobe brings the presets below by name. In the project: `grid`, a name.
- **The scene wins:** choosing a named grid copies its fields into the scene, so the drawing travels with its grid and a later change in `grids.yaml` does not move it. A grid of the scene can be saved under a name: "Save this grid", in Properties.
- The menu entries say what does the same outside: `edit:show`, `edit:grid`.

## The window

- **Properties** with nothing selected: a section "Grid": None, Square, Isometric, Free; then the fields for that kind as `Scrub`s; for Isometric a menu of presets: 64 × 32, 128 × 64, 32 × 16, True 30°. A colour swatch. An eye button shows and hides it.
- **View menu:** Grid (Ctrl+'), Guides (Ctrl+;), Rulers (Ctrl+R), each "Show ..." or "Hide ..." (a label may be a function; the menu has no checks and no submenus). Add them to `docs/design/window.md`.
- **Rulers** (`src/rulers.tsx`): 18 points wide, along the top and left of the stage, numbers in scene units, at steps of 1, 2 or 5 times a power of ten so that labels are at least 50 points apart. A line follows the pointer. They read `zoom` and the view's corner; add `corner` (in view points) to the state for them. The trail (080) stands below the top ruler. Hidden at first.
- **Guides:** drag from a ruler onto the stage to make one; with the Select tool drag it to move it (within 4 points of it, when no shape is under the pointer); drag it back onto the ruler to remove it. A small label shows its place meanwhile. View > Lock guides, View > Clear guides.

The stage grows and shrinks when rulers show, and the size sent with `pointer` must be the stage's own, without them.

## Tests

- A named grid from `grids.yaml`, from the project, and none of that name; the copy in the scene stays when the file changes. `strobe settings check` tells `kind: hex` with its line.
- Round trips; the messages for `"size":[0,32]`, two equal angles, and `"kind":"hex"`. Old scenes save the same.
- `axes` for 64 by 32: the slanted lines have the slope 1/2 and -1/2; a point `from + 3 * a + 2 * b` lies on a line of each.
- Counting the lines for a view at zoom 0.05 and 64: never above 2,000.
- `strobe render` of a scene with grid and guides equals the one without.
- Window: set an isometric grid, picture; show rulers, drag a guide out, picture; at 1000 by 640 as well.

## Left out

Snapping (134), planes (136), tile maps, grids that differ for each layer.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Grid.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
