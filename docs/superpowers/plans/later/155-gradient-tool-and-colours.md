# The gradient tool and the colour panel
<!-- dangle: depends=150 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Edit gradients on the stage by dragging, and choose colours in a proper panel. It carries out "Gradient (Shift+G)" and the Colour section of the mockup (`#clip`).

Files: `crates/strobe-core/src/editor.rs`, new `gradient.rs`, new `tests/gradient.rs`; `src/studio.ts`, new `src/colour.tsx`, `src/properties.tsx`, `src/tools.tsx`, `src/stage.tsx`, `src/commands.ts`, `docs/design/window.md`; `ext/strobe-native/src/lib.rs` (`usedColours`); new `Gradient.test.tsx`.

## The tool (`Tool::Gradient`)

- **Drag across a shape** with a plain fill: a linear gradient from where the drag began to where it ended, from its colour to the same colour at no alpha, or to the current outline colour when there is one. A click selects a shape.
- **With a gradient selected** the stage shows a line from `from` to `to` (white with a dark edge), a round handle at each end, and a small square for each stop, filled with its colour. Drag an end to move it; drag the line to move both; drag a stop along the line; drag a stop away from the line by more than 24 view points to remove it (at least 2 stay); double click the line for a new stop with the colour that is there. Shift keeps steps of 45 degrees. For `radial`, `from` is the middle and a thin circle shows the edge.
- Ends may lie outside the shape. They are kept as parts of the box (150), so go back through `placing([w, h])`. Ends snap (134) to the shape's edges and middle.
- One drag is one undo step. The picked stop is `stop: number | null` in the state.

Commands: `{"do":"style","fill":{...}}` from 150 is enough for the panel and agents; add `{"do":"pick_stop","stop":1}`.

## The colour panel (`src/colour.tsx`)

The mockup's Colour section, used for shapes, text later, and settings. Top to bottom:

1. Two swatches, Fill and Outline. The chosen one has a ring; X swaps which is chosen, Shift+X swaps the colours (both with `inText: false`, 075). A swatch with none shows the red line. A checkered ground shows alpha.
2. **Type** for Fill: None, Solid, Linear gradient, Radial gradient. Changing it keeps the colours: solid takes the first stop's, linear and radial keep all. For Outline: None, Solid. Its width and style come in 157.
3. For a gradient, a bar with its stops, to drag, add (click below the bar) and remove (drag off, or Delete). It and the stage show the same picked stop.
4. The square (more colour to the right, darker below) and the strip of hues. nsh has them: `ColorPicker`, `ColorArea` and `ColorSlider` from `nsh/base`, as `Colour` in `src/properties.tsx` uses them today.
5. Hex (also takes 3, 6 or 8 digits, with or without #), and Alpha as a `Scrub`.
6. **Colours in this project:** up to 16 swatches, the most used in the open file, newest first when equal. `{"do":"state"}` must not work this out each time: `Studio.usedColours()`, asked when the panel opens and when a drag ends.

The hue must not jump to red while dragging through grey or black: keep hue and strength in the panel, and take them from outside only when the colour differs from what the panel last sent.

While dragging in the square, colours change on the stage at once and the whole drag is one undo step. Today each `style` command is a step of its own. Add `"part": true` to `style`: steps with it that follow each other are one, until a command without it. `Scrub` for opacity uses the same.

Today `Colour` in Properties is a button that opens these pieces with 12 fixed swatches. Replace it with this panel, also where 120 uses it. Existing tests press `role:button[Fill colour]` and then `role:button[Fill #ec4899]`; keep those labels or change the tests with a reason.

## Tests

- Engine: a drag from the left edge to the right gives `from [0, 0.5]` and `to [1, 0.5]` on a plain and on a turned shape; moving a stop; removing; at least 2 stay; `part` makes 20 changes one step, and two drags two.
- Window: draw a rectangle, Shift+G, drag, picture; add a stop on the bar, colour it, picture; radial; back to solid; drag the square through black and see the hue stay. The panel at 1000 by 640 scrolls and is not cut off.

## Left out

Transparency tool, named project colours, a pick from the whole screen, gradient outlines.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Gradient.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
