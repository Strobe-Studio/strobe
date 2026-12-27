# Curves with handles, holes, and editing points
<!-- dangle: depends=136 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Today a path has points and is either straight or evenly curved. This plan gives each point its own handles and gives a path further outlines, so it can have holes. It adds the Edit points tool (A). The pen (145), the shape builder (160) and the brush (170) make such paths. It carries out the "Edit points" tool of the mockup.

Files: `crates/strobe-player/src/format.rs`, `tween.rs`, `paint.rs`; `crates/strobe-core/src/editor.rs`, new `points.rs`, new `tests/points.rs`; `src/studio.ts`, `src/tools.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Points.test.tsx`; the template's `scenes` skill.

## The format

```json
{"id":"drop","kind":"path","x":100,"y":50,"w":60,"h":80,"closed":true,"fill":"#3b82f6","points":[[30,0],[60,50,0,-20,0,17],[30,80,17,0,-17,0],[0,50,0,17,0,-20]]}
{"id":"ring","kind":"path","x":0,"y":0,"w":100,"h":100,"closed":true,"fill":"#ef4444","points":[[0,0],[100,0],[100,100],[0,100]],"rings":[[[30,30],[70,30],[70,70],[30,70]]]}
```

- A point is `[x, y]` or `[x, y, inX, inY, outX, outY]`. The last four are the handles, **counted from the point itself**: the first pair bends the line that comes in, the second the line that goes out. `0, 0` is a handle that does nothing.
- A point without handles is a corner. With `"smooth": true` it is curved evenly, as today. So old files look the same, and one point of a smooth path can still have handles of its own.
- `rings`: more closed outlines of the same path, in the same coordinates. A path with rings is filled by the even-odd rule: a ring within the outline is a hole, one beside it a separate piece. Without rings it is filled as today (non-zero). `rings` needs `closed`, and at least 2 points in each.
- `VERSION` stays 1.

In Rust, `points: Vec<Dot>` and `rings: Vec<Vec<Dot>>`:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot { pub at: [f32; 2], pub bend: Option<[f32; 4]> }
impl From<[f32; 2]> for Dot { /* no handles */ }
```

(`paint.rs` has a private `Dot`; rename that one.) Read and write it by hand as a list of 2 or 6 numbers. Any other length is the error "a point is [x, y] or [x, y, inX, inY, outX, outY]". `Shape::from_points` keeps taking plain points. Go through every use of `points` the compiler finds:

- `path()`: the line from point a to b is a cubic with a's out handle and b's in handle, or a straight line when both are nothing. The even curve (Catmull-Rom, already there) gives the handles `(next - before) / 6`. Put that in `fn handles(points: &[Dot], i: usize, closed: bool, smooth: bool) -> [f32; 4]`. Then add the rings.
- `set_box` scales handles too; `reframe` leaves them alone. Both do the rings.
- `settle` and the size of a path: the box fits the **points**, not the curves, as today. Say so in a comment.
- `Painter::shape`: the even-odd rule when there are rings, for the fill and for `clip`. `hits` in `editor.rs` counts crossings over all outlines, by the same rule as the fill.
- `between`: the same number of points in every outline means points and handles are mixed one by one. When only one side has handles at a point, use `handles` for the other. Otherwise `morph`: the first outlines turn into each other; rings that only `b` has show from halfway, rings that only `a` has until halfway.
- `to_text` rounds handles to 2 places.

## Editing points (`points.rs`)

`Tool::Points`. The state gets `points: { picked: number, count: number, kind: "corner" | "smooth" | "split" | null }`.

- With one shape selected, its points show as small white squares with a blue line, picked ones filled blue. Picked points and their neighbours show handles as thin lines with round ends. The outline is a thin blue line. All sizes are in view points, whatever the zoom.
- Click a shape to select it. Click a point to pick it, Shift adds, a box picks several. Drag moves the picked points, with the snapping of 134; Shift keeps the direction level or upright.
- Drag a handle: the other one stays opposite it (`smooth`). With Alt held it moves alone (`split`).
- Alt+click on a point: a corner gets even handles, a curved point becomes a corner.
- Double click on the outline adds a point there without changing the curve (split the cubic).
- Drag the outline between two points: bends that piece, by moving its two handles.
- Delete removes the picked points. A path with fewer than 2 points is removed; a ring with fewer than 3 is dropped.
- A rectangle or ellipse becomes a path the first time a point of it is changed: 4 corners, or 4 points with handles of 0.5523 times the radius. Looking at it changes nothing.

Commands for agents and menus: `{"do":"to_path"}`, `{"do":"set_point","ring":0,"index":2,"point":[30,80,17,0,-17,0]}` (ring 0 is `points`), `{"do":"add_point","ring":0,"after":1,"at":0.5}`, `{"do":"remove_points"}`, `{"do":"point_kind","kind":"corner"}`.

One drag is one undo step. After a change the box is fitted with `reframe`, so what is inside, the pivot and turned shapes stay put. Work in the open holder's coordinates, and go back through the shape's own `placing` for the pointer.

## The window

`src/tools.tsx`: Edit points, key A, icon as `node` in the mockup. Add A to `docs/design/window.md`. In Properties, with points picked: "2 of 7 points" and three buttons: Corner, Smooth, Split. "Turn into a path" in the Edit menu.

## Tests

- Player: round trip of both examples; a list of 3 numbers is an error; `examples/first-bounce` saves the same as before; `handles` on a smooth path gives the same outline as the old code; `set_box` scales handles; half of a tween between a corner and a curved point; the ring example hit in the hole (no) and beside it (yes).
- In `strobe-gpu/tests/picture.rs`: the ring shows the background in its hole, and a shape inside it is clipped to the ring.
- Editor (`tests/points.rs`): move a point of a turned path: the other points stay where they were on screen. Add a point: the outline differs by less than 0.05 anywhere. An ellipse turned into a path differs by less than 0.1 % of its size. Undo after each.
- Window: draw an ellipse, press A, drag its top point, pick Corner, take a picture.

## Left out

Drawing new paths with the pen (145), rounding corners (165), joining two open lines.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Points.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
