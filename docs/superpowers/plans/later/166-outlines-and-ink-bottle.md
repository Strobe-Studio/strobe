# Outlines on shapes, and the Ink bottle
<!-- dangle: depends=165 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Give any shape an outline with a click, put it inside, on or outside the edge, restyle or remove one side, and part it from its shape. It carries out "Outlines" in `docs/design/lines.md` and "Ink bottle (S)" of the mockup.

Files: `crates/strobe-player/src/format.rs`, `line.rs`, `paint.rs`, `tween.rs`; `crates/strobe-gpu/src/lib.rs`; `crates/strobe-core/src/editor.rs`, new `outline.rs`, new `tests/outline.rs`; `src/line.tsx`, `src/tools.tsx`, `src/stage.tsx`, `src/commands.ts`, `src/tabs.ts`, `docs/design/window.md`, new `Outline.test.tsx`.

## The format

```json
{"id":"box","kind":"rect","x":0,"y":0,"w":200,"h":100,"fill":"#ffcf3f","stroke":"#22252b","width":6,
 "line":{"edge":"outside","from":25,"sides":[{"at":2,"none":true},{"at":0,"stroke":"#ef4444","width":2,"line":{"style":"dashed"}}]}}
```

- `edge`: `inside`, `on` (left out), `outside`. Only on closed shapes with the kinds rect, ellipse, path and text; else an error.
- `from`, 0 to 100: where the graph, the dashes and the start of a closed outline begin.
- `sides`: `at` is a number, or `[ring, n]` for a path with `rings` (140; ring 0 is the outer one). A rectangle: 0 top, 1 right, 2 bottom, 3 left. A path: side n goes from point n to the next. An ellipse and a text have no sides. Each entry has `none: true`, or any of `stroke`, `width` and `line` (without `edge`, `from` and `sides`); what is left out is the outline's. The same side twice, or one that is not there, is an error.
- A rounded corner (165) is shared: each side goes to the middle of it.
- `add_point` and `remove_points` (140), the knife, Split and "Turn into a path" must renumber `sides`. Splitting a side gives both halves its look. Write one function `renumber(line, from_old: &[Option<usize>])` and use it in all of them.
- The Edit points tool goes on as before.

## Drawing

**Inside and outside.** The line is worked out with twice the width, centred on the edge.

- **Inside:** `clip(shape)`, then the line, `unclip`.
- **Outside:** the line's area without the shape's. A new step `Step::Cut(range)`: draws these triangles into the stencil the way `Unclip` does (one less where it is the present depth), but the painter's depth stays. So: `clip(line)`, `cut(shape)`, one rectangle in the color, `unclip(line)`. `Unclip` only touches places that still have the present depth, so the cut part is not lowered twice. A shape with holes uses its own fill rule: `cut` takes the same tessellated fill as `clip` does.
- In a mask (180): inside adds nothing, outside adds the line with twice its width. For an unfilled shape in a mask, outside then also covers the inner half; accept it.
- The order stays: fill, what is inside, outline.

Test that `Cut` and `Unclip` work with triangles that lie over each other and at depth 3.

**Sides.** Join neighbouring sides that look the same into runs. Each run is an open line of its own with its caps; one run round the whole is closed. Widths and dashes count on the whole outline from `from` on, and a run shows its part. Where two runs of different looks meet, both have round ends there, whatever `cap` says, so no notch shows.

**Tweens.** Sides mix one by one when both keys have the same number of points; `from` takes the shorter way round. In a `morph` between different numbers of points the sides of the first key would sit anywhere, so the outline is drawn whole until the second key; `strobe check` says "The outline of box has sides of its own, but its number of points changes on the way."

## The Ink bottle (`Tool::Ink`, S)

- A click on a shape gives it the current outline: color, width and the whole `line` (157); on one without an outline adds it. Reach: 6 view points around the edge, or anywhere on the fill. Shapes in groups too. For an instance: "Ball is a clip. Open it to change its outline."
- **Alt and click** on the edge does only the nearest side. While Alt is held the side under the pointer lights up.
- Dragging does every shape passed over, as one undo step.
- With the outline color none it removes the outline, or with Alt that side.
- On an open line it changes the line.
- `{"do":"ink_at","x":..,"y":..,"side":false}` for agents.

## One side

With one shape selected and the Edit points tool or the Move tool: double click on its edge would open or add a point, so choosing a side is **Alt and click on the edge** with Move. The chosen side is drawn blue, `side: [ring, n] | null` is in the state, Shift adds more. Now the Outline section of Properties is about that side: its title says "Outline, 1 side", every field works on it, Delete removes it (`none`), and "Whole outline" goes back. `{"do":"pick_side","at":0}`, and `{"do":"line","sides":[0],…}` for agents.

## Properties

The section Outline (157) for a closed shape gets **Edge:** three small buttons Inside, On the edge, Outside. **Add outline** when there is none: color from the outline swatch, else `#22252b`; width from the last line, else 4. "Remove outline" in its menu.

## Separate the outline

Edit menu, and in the section's menu: **Separate the outline**. `{"do":"separate_outline"}`.

- A new shape right in front of the old one: the same kind, box, turn, points, rings, `round` and pivot, no fill, nothing inside, with `stroke`, `width` and `line`, named "<name> outline". The old one loses its outline.
- **In every key of the layer** that has this id, with one new id for all, so both go on moving. Say so in the note: "Separated on 4 keys."
- With `edge` inside or outside the new line needs that word to look the same, so it stays a closed path with `edge`.
- The new line is selected.
- Ties (060) of the outline color go along with it.

## Tests

- Round trip; each error; both examples unchanged.
- Pixels: a square of 100 with width 10: `inside` paints 5 units inside the edge and nothing outside; `outside` the other way; half see-through over a fill does not darken; a ring's hole counts as an edge; a turned shape inside a clipped group.
- `Cut` at depth 0, 1 and 3, compared with the picture made on the processor side where that is possible.
- Sides: each side of a rectangle none in turn; a point added to a path keeps the look of the others; remove a point; the knife through a shape with a red side.
- Resize and reshape: the outline follows.
- Ink on, off, one side, a drag over three shapes and one undo.
- Separate: picture before and after equal within 2 of 255, on a key and between keys; undo.
- Window: Ink bottle on a filled ellipse, Alt and click on a rectangle's top, set it dashed and red, Edge outside, picture.

## Left out

The width graph on outlines (167), a gradient along an outline, sides of ellipses and letters.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Outline.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
