# The Width tool and the width graph
<!-- dangle: depends=166 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Drag anywhere on a line to make it thicker or thinner there, or draw its width as a graph in Properties. Both change the same points. It carries out "Changing width" in `docs/design/lines.md`.

Files: `crates/strobe-core/src/editor.rs`, new `widths.rs`, new `tests/widths.rs`, `project.rs` (`brushes/widths.json`); `ext/strobe-native/src/lib.rs`, `src/studio.ts`; new `src/graph.tsx`, `src/line.tsx`, `src/tools.tsx`, `docs/design/window.md`, new `Width.test.tsx`.

## The points

The list `widths` (156), and nothing beside it. All commands work on the picked line; `i` is the place in the list.

| Command | Does |
|---|---|
| `{"do":"add_width","at":40,"width":120}` | Without `width`: what the graph has there |
| `{"do":"set_width","i":2,"at":45,"width":60,"sharp":true}` | Each may be left out. A point cannot pass its neighbours. |
| `{"do":"remove_widths","i":[2]}` | The first and last stay; with only those two at 100 the list goes from the file |
| `{"do":"width_shape","name":"thin-ends"}` | A ready-made or saved one |
| `{"do":"flip_width"}` | Start becomes end. Swaps nothing else. |
| `{"do":"save_width","name":"Whip"}`, `{"do":"forget_width","name":"Whip"}` | Writes the project's file |

- A line without `widths` counts as `[[0,100],[100,100]]`; one with `ink` shows ink's own points in grey, and the first change writes them all.
- **Closed outlines:** the first and last point are one: changing one changes the other. `{"do":"line","from":25}` moves the start.
- Adding a point where the graph is curved can move the graph by a few percent beside it (at most 3.4 in a trial), since each point sets its own slope. That is expected; the point itself is exact.
- With several lines selected the ready shapes, Flip and saved shapes work on all; single points only with one.
- `"part": true` joins a drag into one undo step.

**Ready-made:** `even` (no list), `thin-ends` `[[0,0],[50,100],[100,0]]`, `thick-to-thin` `[[0,100],[100,0]]`, `swelling` `[[0,40],[50,100],[100,40]]`.

**Saved:** `brushes/widths.json`, one for the project, written with the stamp rules of `fonts/styles.json`:

```json
{"strobe":1,"widths":[{"name":"Whip","points":[[0,100],[30,60],[100,0]]}]}
```

Using one copies its points. A name that is taken: "There is already a width shape called Whip. Replace it?" `brushes/` joins the folders that `misplaced` and `project-layout` know.

## The Width tool (`Tool::Width`, U, icon `width`)

- Near a line (reach 10 view points from its edge) a mark across the line shows where a point would be, through `hover` (145).
- **Press and drag:** a point there; the distance from the middle line to the pointer is half the width, on whichever side one pulls. The label beside the pointer says "130 %". Below 3 view points it becomes 0.
- Points show as a small diamond in the middle, with a line across to a round handle at each edge. Drag a handle: the width. Drag the diamond along the line: the place. Click picks it, Delete removes it, double click changes smooth and sharp. Shift while dragging a handle keeps to steps of 10 %.
- The width goes to 400 %. When someone pulls further, stop there.
- On a closed outline the start shows as a small ring that can be dragged round it.
- Pointer positions go back through groups and turned shapes the way 140 does it. Where a line crosses itself, take the crossing line whose middle is nearest to the pointer; while dragging stay on it.
- On a filled shape without an outline: "This shape has no line. Add an outline first."

## The graph (src/graph.tsx)

In the section Line or Outline, under Width, 96 points high and as wide as the panel, drawn on nsh's `Canvas` with the curve from the engine: `Studio.widthCurve(points, count)`. **Do not write the curve a second time in TSX.**

- Left is the start of the line, right the end, filled below the curve like the line itself. Lines at 0, 50 and 100 %; the top is 100 % or the next 50 above the highest point.
- Click on empty room adds a point. Drag moves it, the stage follows at once. Double click: smooth or sharp. Delete removes the picked one. Its place and width stand below as two scrubs, for typing.
- The point picked here is picked on the stage and the other way round: `widthPoint: number | null` in the state.
- Arrow keys move the picked point by 1 %, with Shift by 10, when the graph has the focus.
- Below: a drawn menu of ready and saved shapes, **Flip**, **Save…**.
- On a closed outline a scrub "Starts at".
- Several lines with different graphs: "Mixed", grey, with the menu still working.

The graph is an own component (`points`, `onChange`, `curve`), since pressure (170) and brushes (174) show it too.

## Tweens

Each key has its list. On a frame between keys the tool and the graph show the mixed line; changing it there makes a key, as any change does, with the points 156 bakes. When the count differs from the next key's a hint says "The next key has 3 points, this one 5. The widths blend." Nothing has to be fixed.

## Tests

- Each command and its undo; neighbours not passed; 0 and 400 %; closed outlines keep both ends equal; `from`.
- Pointer: drag 15 away from the middle of a line of width 10: 300 %. The same in a turned, stretched group. A crossing: the drag stays on its line.
- Saved shapes: written, used on another line, forgotten; a change of the file from outside shows.
- The tween: a swelling at 20 % on key 1 and at 80 % on key 13 is at 50 % on frame 7.
- Window: draw a pencil line, U, drag two places, picture; the graph shows both points; drag one in the graph, picture during the drag (the stage has followed); Swelling, Flip, save as "Whip", use it on an ellipse's outline and move its start, picture.
- Time: a drag on a line with 200 points answers in under 8 ms in a release build. Print it.

## Left out

A width of its own for each side of the line, a graph for color or opacity.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core widths` and `scripts/hidden.sh nsh test --target linux Width.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
