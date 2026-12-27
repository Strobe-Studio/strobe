# Add, subtract, intersect, and the shape builder
<!-- dangle: depends=157 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Make one shape out of several. It carries out "Shape builder" of the mockup, and gives 165, 170, 172 and 175 the geometry they need.

Files: `crates/strobe-core/Cargo.toml`, new `crates/strobe-core/src/combine.rs`, `editor.rs`, `lib.rs`, new `tests/combine.rs`; `src/studio.ts`, `src/tools.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Combine.test.tsx`.

## The geometry

lyon, which draws, cannot combine outlines. Use `linesweeper = "0.5"` and `kurbo = "0.13"` (both MIT or Apache-2.0) in `strobe-core` only; the player must not get them. linesweeper keeps curves as curves: `binary_op(&a, &b, FillRule::NonZero, BinaryOp::Difference)` gives `Contours`, each with `path`, `outer` and `parent`. It was tried for this plan: a circle cut out of a square gives the square and a hole made of curves; 200 brush dabs joined in one call took 65 ms, one call for each took 580 ms.

It calls itself an early beta. So all calls go through one function, and nothing else in Strobe names the crate:

```rust
pub enum Op { Add, Subtract, Intersect, Exclude }
/// Combines two areas, given and answered as closed outlines. Even-odd holes in, holes out.
pub fn combine(a: &BezPath, b: &BezPath, op: Op) -> Result<Vec<Area>, String>
/// One piece: its outline and its holes.
pub struct Area { pub outline: BezPath, pub holes: Vec<BezPath> }
pub fn from_shape(s: &Shape) -> BezPath   // in its holder's coordinates, through path()
pub fn to_shapes(areas: Vec<Area>, like: &Shape) -> Vec<Shape>
```

- Inside `combine`: `std::panic::catch_unwind`; check the result (numbers finite; the area of a sum not smaller than the larger part, of an intersection not larger than the smaller, within 0.1 %). When it fails, move `b` by 0.001 and try once more; then answer "These shapes could not be combined. Move one of them a little and try again."
- **A path with holes** goes in with holes running the other way round, so that `NonZero` is right for all. Turn outlines with a negative area round first (`reverse_subpaths`).
- **Tidy the result:** linesweeper leaves points in the middle of straight sides, and pieces of 0.0001 length where curves meet. Drop pieces shorter than 0.01, join straight pieces that run on in the same direction (0.01 degrees), and drop areas under 0.01 square units. A square and a square side by side must give 4 points, not 6.
- `to_shapes`: one `path` for each area, with handles (140) and `rings` for holes, box fitted, no turn.

What goes in: rectangles, ellipses, paths (open ones closed by a straight line), groups as the sum of what they hold. Not pictures, SVG drawings and clips: "Star is a clip. Break it apart first."

## Commands

`{"do":"combine","how":"add"}` (`subtract`, `intersect`, `exclude`) on two or more selected shapes of one holder, on this key:

- The result takes the place, id, name, colours and what is `inside` from the shape **furthest back**; what is inside keeps its place on screen. `subtract` cuts all others out of that one.
- Several pieces from `add` and the rest: one shape with `rings` when they came from one shape's outline, so colours, ids and tweens stay whole. `{"do":"split_pieces"}` makes a shape of each separate piece.
- Nothing left: "These shapes do not overlap, so nothing would be left."
- A turned shape comes out unturned with its points turned. A gradient fill (150) is moved so it looks the same: put `from` and `to` through the old and back through the new box.

Edit menu, one line each, since it has no submenus: Add shapes (Ctrl+Alt+A), Subtract shapes (Ctrl+Alt+S), Intersect shapes (Ctrl+Alt+I), Exclude shapes (Ctrl+Alt+X), Split into pieces. The menu is long by now: at 1000 by 640 its last line must still be reachable. With two or more shapes selected Properties shows the four as buttons.

## The shape builder (`Tool::Builder`)

Works on the selected shapes; with fewer than two selected, a press selects as usual and Shift adds.

- When it starts, cut the shapes into all their separate cells: begin with the first shape as one cell; for each next shape `s`, every cell becomes `cell - s` and `cell ∩ s`, and what is left of `s` outside all cells joins. At most 12 shapes and 200 cells: "Select fewer shapes for the shape builder."
- Moving over a cell shades it with fine dots (`hover` from 145). Dragging across cells collects them. On release they become one shape, with the colours of the cell where the drag began. The rest of each shape stays as it was, less the cells that were taken. **With Alt** the cells are removed instead, and the pointer shows a minus.
- Each release is one undo step, and the cells are worked out again.

Icon `shape`, no key, name "Shape builder". `TOOLS` in `src/tools.tsx` wants a key for each tool: make `key` optional there, in the tool's label and in the commands made from it.

## Tests

- `combine`: areas for square and circle for all four ops within 0.1 % of the exact numbers; squares that share a side, a corner, or are the same; a hole that becomes open at the side; a shape with a hole minus one that covers the hole.
- 2,000 random pairs (rectangles, ellipses, turned, some with whole numbers so sides fall together; a fixed seed): no error, and sampled points are inside or outside as they should be, except those within 0.05 of an outline.
- Colours, inside, id and gradient of the result. Undo.
- Builder: two overlapping circles have 3 cells; dragging over all gives one shape; Alt on the middle leaves two moons.
- Window: two overlapping shapes, Subtract, picture; builder with a drag, picture.

## Left out

Knife and corners (165), turning lines into shapes (170), the eraser (172), keeping the parts to change later, over several keys at once.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Combine.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
