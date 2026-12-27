# The eraser
<!-- dangle: depends=170 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Rub parts of shapes and lines away, as in Flash. It carries out "Eraser (E)" of the mockup. What is a line stays a line.

Files: `crates/strobe-core/src/editor.rs`, new `eraser.rs`, new `tests/eraser.rs`; `src/stage.tsx`, `src/tools.tsx`, `src/properties.tsx`, `src/tabs.ts`, `docs/design/window.md`, new `Eraser.test.tsx`.

## The eraser (`Tool::Eraser`, E, icon `eraser`)

- The stroke of 170 with its own `size` (24) and `smooth`: `{"do":"eraser","size":24}`. On release its area, made like a filled stroke, is subtracted from every shape it touches on the current layer or in the open holder. With shapes selected: from those only. A pen turned round erases whatever the tool is.
- While rubbing, show the stroke in the background's color at 80 %.
- **Fills:** subtract in one call of `combine` for each shape, then `neat` (170). What remains keeps id, colors and inside. A shape with nothing left is removed. A shape in two pieces stays one shape with `rings`; Split into pieces (160) parts it. Rectangles and ellipses become paths.
- **Lines** are cut where the eraser covers their middle, with the cutting of 165. Each rest stays a line with its color, width and style, and with **its own part of `widths`**: read the graph at both ends of the part, keep the points between, and stretch the places to 0 to 100. The longest rest keeps the id. Rubbing only along a line's edge does nothing to it.
- **A filled shape with an outline:** the fill is cut. The new edge gets no outline: put `none` in `sides` (166) for the sides that lie on the eraser's edge, so only the old outline is seen, as in Flash.
- Dashes and wobble of a rest may shift. That is accepted.
- Groups: each shape inside. Pictures, SVG drawings and clips are left alone; when only such things were touched: "The eraser works on shapes. Break the clip apart first."
- Only this key changes. The tween to the next key goes on as a morph.
- `{"do":"erase","points":[[x,y],…],"size":24}` for agents, in the scene's units.

165's knife cuts lines too: move the part that shares out `widths` into one function `part_of(widths, from, to)` and use it in both.

## The window

The tool beside Brush. Properties shows Size and Smoothing with nothing selected; `[` and `]` change this size while the eraser is in hand. The pointer is a ring of the real size. Add E to `docs/design/window.md`.

## Tests

- Through a square: two pieces and one id. Over a whole shape: removed. A selected shape protects the others. Undo.
- Across an ink line with a swelling in the middle: two lines, each as thick at the cut as the line was there, and a picture equal outside the rubbed area.
- Through a square with an outline: the cut edges have none.
- In a turned group; on a gradient (looks unbroken).
- A stroke of 300 places over 50 shapes: under 300 ms in a release build. Print it.
- Window: two strokes and a filled ellipse, rub through all, picture.

## Left out

Erasing in pictures (the pixel tools), a soft eraser, erasing on several keys.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core eraser` and `scripts/hidden.sh nsh test --target linux Eraser.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
