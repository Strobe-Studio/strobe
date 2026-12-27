# Drawing on the top, left and right planes
<!-- dangle: depends=134 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

On an isometric grid the user picks top, left or right, and what they draw lies on that plane. "Fit to plane" puts flat art on it, "Take off plane" makes it flat again. It carries out "Planes, as in Affinity" in `docs/design/maps.md`.

Files: `crates/strobe-core/src/grid.rs`, `editor.rs`, `snap.rs`, new `tests/planes.rs`; `src/studio.ts`, `src/stage.tsx`, `src/properties.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Planes.test.tsx`; the template's `drawing` skill.

## No new format

A shape on a plane is an ordinary shape with `rot`, `skew`, `w` and `h`. Those four, with `x`, `y` and `flip`, can hold every slant, turn and stretch there is (`set_placing` in `format.rs` finds them), for shapes, groups, pictures and clips. The file does not say "this is on the left plane", so nothing can disagree and the player needs to know nothing. The chosen plane belongs to the editor, not the file.

With `t` the grid's angle, `atan(h / w)` of the tile's `size`, `c = cos t`, `s = sin t` (2:1 gives 26.565 degrees), a plane is a 2 by 2 matrix. Its columns say where one unit to the right and one unit down go. Lengths along the grid's lines stay true, as in Affinity:

| Plane | right | down | Shape with flat size w, h | At 2:1 |
|---|---|---|---|---|
| `top` | (c, s) | (-c, s) | `rot = t`, `w`, `h * sin 2t`, `skew = -(90 - 2t)` | rot 26.565, h × 0.8, skew -36.87 |
| `left` | (c, s) | (0, 1) | `rot = t`, `w`, `h * c`, `skew = t` | rot 26.565, h × 0.894, skew 26.565 |
| `right` | (c, -s) | (0, 1) | `rot = -t`, `w`, `h * c`, `skew = -t` | rot -26.565, h × 0.894, skew -26.565 |

A square of 100 on the top plane at 2:1:

```json
{"id":"tile","kind":"rect","x":100,"y":100,"w":100,"h":80,"rot":26.57,"skew":-36.87,"fill":"#22c55e"}
```

Do not write the table's formulas into code. Write `pub fn plane(grid: &Grid, side: Side) -> Option<[[f32; 2]; 2]>` and use `set_placing`; the table is for the tests. `free` grids have one plane, their two directions; `square` grids have none.

`rot` and `skew` are saved with 2 decimals. On a shape 1,000 units wide that is up to 0.1 units, so corners would no longer meet after saving. Round these two to 4 decimals in `to_text`, dropping zeros at the end, and check that old files (which have at most 2) save the same.

**Tweens** mix `rot`, `skew`, `w` and `h` each by itself. On one plane `rot` and `skew` are equal in both keys, so a shape stays on its plane all the way, also while it grows. From one plane to another it swings over in one smooth movement. A test pins both.

## Drawing on a plane

`Editor` gets `side: Option<Side>` (`None` is flat), used only when the scene has an `iso` or `free` grid.

- **Rectangle, ellipse:** take both ends of the drag back through the plane's matrix, make the flat box there (Shift: a square on the plane), and place it with `set_placing` so its first corner is where the drag began.
- **Line:** Shift keeps to the plane's two directions instead of steps of 45 degrees.
- **Pencil, pen, points:** drawn as seen, only snapped (134) to the plane's lines.
- **Pasted shapes and placed pictures and clips** stay flat. Fit to plane is one key away.
- **Sizing** by the handles works along the shape's own slanted sides. If 070 left sizing with `turn(p, c, -rot)`, change it here to go through the inverse of `placing`, or a slanted shape will not follow the pointer.
- An outline keeps its even width on the screen; it is not slanted. Outlines of shapes in a group that is fitted are, since they belong to the group's inside.

`snap.rs` uses the lines of the chosen plane.

## Fit and take off

With P the plane's matrix and M the selected shape's 2 by 2 part:

- `{"do":"plane_fit","side":"left"}` (left out: the current one): the new part is `P * M`. The middle of the bounds of all that is selected stays where it is; several shapes keep their places among each other **on the plane** (their middles go through P too).
- `{"do":"plane_off"}`: the new part is `inverse(P) * M`, with the plane for which the result has the least `skew`. When none gives less than 0.5 degrees: "This is not on a plane of this grid." A shape that was turned before it was fitted comes back turned.

Both act on the selection, are one undo step, and change only the current key, as moving does. Something fitted by hand to the same angles can be taken off too, since nothing is remembered.

## The window

- When the scene has an isometric grid, three small buttons appear at the bottom left of the stage, each a cube with one face filled: Top, Left, Right, and Flat before them. Keys: Alt+1 top, Alt+2 left, Alt+3 right, Alt+0 flat (`inText: false`, 075). The zoom label and the magnet are at the bottom right and captions in the middle, so nothing may overlap at 1000 by 640.
- The grid's lines that belong to the chosen plane are drawn stronger, the third set weaker.
- Edit menu: Fit to plane (Ctrl+Alt+F), Take off plane (Ctrl+Alt+Shift+F). Also in the right click menu, and as two buttons in Properties under Position and size when there is such a grid.
- Commands: `{"do":"side","side":"top"}` or `null`. The state gets `side`. Add the keys to `docs/design/window.md`.

## Tests (`tests/planes.rs`)

- The table for 2:1 and for true 30 degrees, within 0.01.
- On a 64 by 32 grid (`up` left out, so 32) a tile's side is 35.777 long. A square of that side on the top plane, and rectangles 35.777 wide and 32 high on the left and right planes: their corners lie on crossings. A box from these three: shared corners are within 0.01 of each other, also after `to_text` and `parse`.
- Fit, then take off, gives the first shape back within 0.01: a rectangle, one turned by 20 degrees, a flipped picture, a group with a stretched view, a clip.
- Drawing a rectangle on the left plane from crossing to crossing lands on crossings.
- Tween on one plane: at every tenth the shape is on the plane. From top to right: `w` and `h` never shrink below the smaller end.
- Dragging a corner handle of a slanted shape keeps the opposite corner in place and the pulled one under the pointer.
- Window: isometric grid, draw one rectangle on each plane to make a cube, fit a pasted circle on the left face. Look at the picture: no gaps between the faces.

## The guide for agents

In the `drawing` skill: the table at 2:1, for agents that write files by hand, and the cube as an example.

## Left out

Text on planes (step 3 uses `plane_fit` as it is), tile maps, perspective, shapes that move from plane to plane by themselves.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Planes.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
