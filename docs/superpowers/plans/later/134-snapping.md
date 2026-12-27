# Snapping to grid, guides, page and shapes
<!-- dangle: depends=132 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

What is drawn or moved falls into place: on the grid, guides, the page, and other shapes' edges, middles and points. Each has its own switch, and lines show what is being snapped to. It carries out "Snapping" in `docs/design/maps.md`.

Files: `crates/strobe-core/src/editor.rs`, new `snap.rs`, `grid.rs`, new `tests/snap.rs`; `src/studio.ts`, `src/stage.tsx`, `src/commands.ts`, `src/tabs.ts`, `App.tsx` (Alt), new `Snap.test.tsx`; `docs/design/window.md`.

## The one function

```rust
/// What to look at. All are the user's own choice and are not in the file.
#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct Snap { pub on: bool, pub grid: bool, pub guides: bool, pub page: bool, pub shapes: bool }
/// Where the points want to go, and the lines that show why.
pub struct Pull { pub by: P, pub lines: Vec<(P, P)>, pub dots: Vec<P> }
/// `points` are the places of the moving thing that may snap, in the scene. `reach` is 7 view points in scene units.
pub fn pull(points: &[P], around: &Around, snap: &Snap, reach: f32) -> Pull
```

`Around` holds what can be snapped to, worked out **once, when the drag begins**: the grid; guides; the page's four edges and two middles; and for each visible shape on the frame that is not being moved, on all layers that are not hidden, its bounds' edges and middle, its corners and its path's points (in the scene's coordinates, through its holders). At most 2,000 shapes, those nearest to the view's middle first. Shapes inside a closed group count as the group only.

How it chooses, in this order:

1. **A point on a point:** a corner or a path's point within `reach` in both directions wins outright.
2. **Upright and level lines** (guides, page, edges, middles): x and y are looked for separately; the nearest wins in each.
3. **The grid.** Square and free: the nearest crossing, each direction by itself, so a point can sit on one line only. Isometric: write the point as `from + u * a + v * b` with the two lines of the current plane (top: the two slanted ones; left and right: one slanted and the upright one; until 136 always top) and round `u` and `v` each when within `reach`. Divisions count when they are shown. A direction that step 2 has settled is left alone on a square grid; on other grids the grid is used only when step 2 found nothing.

## Who uses it

| Doing | Points that may snap |
|---|---|
| Moving shapes | the four corners, the middle and the pivot of the bounds of all that is moved; with one path, its points too |
| Sizing | the corner or edge being pulled; an edge only in its own direction |
| Drawing a rectangle, an ellipse, a line | both ends |
| Pencil | nothing |
| Dragging a guide, a pivot | that one place (a guide not to other guides) |

With Shift (straight, square) the direction is kept: snap along it only. Shapes in an open holder snap in the scene's coordinates; go through `space()` and back. **Holding Ctrl** turns all snapping off for the moment (Cmd on a Mac). Ctrl on a press still means "pick deep", so read it from the moves, not the press: add `free: bool` to `Command::Pointer`, sent on `move` and `up`.

The first 3 view points of a drag are no drag, as today; the pull works after that. A shape already on a line must not jump when it is only clicked.

`paint` draws `lines` in `#f472b6`, 1 pixel, from the moved thing to what it met and a little past it, and `dots` as small crosses. They go when the drag ends.

## Commands and window

- `{"do":"snap","on":true,"grid":true,"guides":true,"page":true,"shapes":true}`, each may be left out. Remembered by the window and sent to each scene that opens, like `show` in 132. How it begins is a setting: `grids.snap.on`, `.grid`, `.guides`, `.page`, `.shapes` and `.reach` (7), one entry each in `SETTINGS` (062), all on; so they are on the Preferences page and in `strobe settings`.
- View menu: Snapping (Ctrl+Shift+;) and below it Snap to grid, guides, page, shapes. Their labels say what a press does, as in 132 ("Snap to the grid", "Do not snap to the grid"). A small magnet button at the bottom right of the stage left of the zoom label: press for on and off, right click for the four switches. Its label says "Snapping is on".
- Arrow keys stay "one frame back or on". Alt+arrows move the selection by 1 unit, with Shift by 10; with the grid shown and snapped to, by one grid step along its lines. They need `inText: false` (075) and `repeat`, which `bindKeys` gives only to keys without `+` today. Letting go of Alt afterwards must not open the menu (`alone` in `App.tsx`). This is `{"do":"nudge","by":[1,0]}`; repeated nudges within a second are one undo step.

## Tests (`tests/snap.rs`)

- Moving a square to 3 view points from another's edge puts it on the edge exactly, at zoom 1 and at 8; at 9 points it does not.
- Each switch turns off its own kind only. `free` turns off all.
- An isometric grid of 64 by 32: a corner dropped near `from + 2a + b` lands on it within 0.001.
- A point on a point wins over a nearer line.
- With Shift, a level move stays level while it snaps to an upright guide.
- A turned shape snaps with its real corners. A shape in a turned group lands on a guide on the screen.
- A click without a drag changes nothing, although the shape is off the grid.
- 5,000 shapes: gathering takes under 5 ms and each move under 0.5 ms (a release-build test that prints the times; the limit is 10 times that, so slow machines pass).
- Window: draw two shapes and drag one near the other, using `dragAndHold` for a picture with the pink line.

## Left out

Snapping in time, equal distances between shapes, snapping while drawing with the pen (145 calls `pull` itself), planes (136).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Snap.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
