# Knife, and round corners
<!-- dangle: depends=160 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Cut shapes in two with a line, and round corners by dragging. It carries out "Knife" and "Round corners" of the mockup.

Files: `crates/strobe-player/src/format.rs`, `tween.rs`; `crates/strobe-core/src/editor.rs`, new `cut.rs`, new `tests/cut.rs`; `src/studio.ts`, `src/tools.tsx`, `src/properties.tsx`, `docs/design/window.md`, new `Corners.test.tsx`; the template's `scenes` skill.

## The format: `round`

```json
{"id":"back","kind":"rect","x":0,"y":0,"w":200,"h":60,"round":16,"fill":"#ffcf3f"}
{"id":"star","kind":"path","x":0,"y":0,"w":100,"h":90,"closed":true,"round":6,"points":[[50,0],[100,90],[0,90]],"fill":"#f97316"}
```

- `round` is a radius in the shape's own units. Left out: 0. On a `rect` and on corners of a `path` where two straight lines meet (both without handles there, and not `smooth`). On other kinds an error. Not negative. `VERSION` stays 1.
- A corner takes at most half of its shorter side, so a very large `round` on a rectangle gives a pill. The number in the file stays as written.
- The radius does not change when the box is resized: corners stay round and even. That is what makes a pinned button background (060) work. When the shape sits in a stretched group, it stretches with the group.
- Tween: mixed like `w`. `morph` works on the rounded outline already, and gives a path without `round`.
- In `path()`: `add_rounded_rectangle` with `BorderRadii::new(round)` for a rect (it is there with 0 now). For a path work the corners out yourself: along each side go `round / tan(half the angle)` from the corner and join with one cubic. lyon's `add_rounded_polygon` does not fit, since a path may have curves too. Rings as well.

## Round corners (`Tool::Corner`)

- With a `rect` or a path selected, a small ring shows inside each corner that can be rounded, at the radius or at least 12 view points in. Drag one towards the middle: all corners of that shape round together and a label shows the number. Dragging back to the corner gives 0 and removes the field.
- **One corner only:** first pick it with the Edit points tool, then use this tool; or drag with Alt. That corner is then **made of points**: it is replaced by two points with handles, and `round` does not know it any more. A rectangle becomes a path (140). Say it in Properties: "1 corner rounded by itself".
- Properties: "Corners" as a `Scrub` beside W and H for a rectangle, or a path with straight corners. `{"do":"place","round":16}`.

## Knife (`Tool::Knife`)

- Drag a straight line. Every selected shape that the line crosses **all the way** is cut; with nothing selected, every shape of the current layer (or open holder) it crosses. Shift: steps of 45 degrees, on a plane the plane's directions. Snapping (134) works.
- Closed shapes: `combine` (160) with a half plane on each side of the line, large enough to cover the shape. Two shapes with holes and curves right. The piece with the larger area keeps the id, so its tween goes on; the other gets a new one and stands right in front. Both keep the colours; a gradient looks unbroken over the cut (move `from` and `to` as in 160). What is inside goes into both, each with new ids in the second.
- Open lines are cut where the knife crosses them, into two or more lines, without `combine`: split the cubic at the crossing. Each part keeps color, width and style, and its own part of `line.widths` (156): read the graph at both ends of the part, keep the points between, stretch the places to 0 to 100. Arrowheads stay at the old ends only. Together the parts look like the line before, apart from dashes and wobble.
- Groups: each shape inside is cut, and the group stays one. Pictures, SVG drawings and clips are not cut; if the line crosses only such things: "The knife cuts shapes. Break the clip apart first."
- The cut shapes are selected afterwards. One undo step. Icon `knife`, no key.
- `{"do":"cut","from":[x,y],"to":[x,y]}` for agents, in the scene's units.

## Tests

- Round trip of `round`; a scene without it saves the same; `round` on an ellipse is an error; the pill; half of a tween.
- A square of 100 with `round` 20 has the area 100² - (4 - π) · 20² within 0.1 %, as a rect and as a path. One corner made of points: a quarter of that.
- Resizing keeps the radius; a stretched instance of a clip with pins too.
- Cut a ring in the middle: two halves whose areas add up; a line that ends inside a shape does nothing; a cut along a side does nothing; an open curve gives two that together have the old length; a square with a shape inside.
- Tween after a cut: the larger half still moves.
- Window: round a rectangle by dragging, picture; cut it, move one half away, picture.

## Left out

Cutting along a free line, corners cut off straight or inwards, cutting pictures.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Corners.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
