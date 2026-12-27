# Line styles in Properties
<!-- dangle: depends=156 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Change a line's color, width, style, ends, corners and arrowheads in Properties at any time, for one line or many together. It carries out "A line stays a line" in `docs/design/lines.md`. Styles are done in the player since 156.

Files: `crates/strobe-core/src/editor.rs`, new `tests/lines.rs`; `src/studio.ts` (types), new `src/line.tsx`, `src/properties.tsx`, `src/icons.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Line.test.tsx`.

## Many lines together

The state's `selection` (as Fill and Opacity use it today) gets `line`: for each field the value all selected shapes share, or `mixed`. Shapes in selected groups count, as for color. Clips and pictures do not; when nothing selected can have a line, the section is not there.

- Setting a field changes **only that field** on every selected shape. Three lines with different widths made dashed keep their widths.
- **Width with different values:** the field shows "Mixed". Typing sets all. Dragging the scrub multiplies: all grow by the same part, so thick stays thicker than thin. `{"do":"line","times":1.1}`.
- With nothing selected the section shows what the next line gets. The window remembers it with the current colors. All drawing tools use it, except a style on Rectangle and Ellipse when the outline is none.
- One drag is one undo step (`"part": true`, 155).

Commands: `{"do":"line",…}` from 156, plus `{"do":"line","width":6}` and `{"do":"line","stroke":"#22252b"}` so an agent changes all in one. `style` keeps working.

**Same look elsewhere:** "Copy look" and "Paste look" (Ctrl+Alt+C, Ctrl+Alt+V; check in `docs/design/window.md` that they are free) carry fill, color, width and the whole `line`. When 075 already has something like it, extend that.

## The section "Line" (src/line.tsx)

For a closed shape it is called **Outline**. From top to bottom, in the panel's present width:

1. The color swatch (155) and **Width** as a `Scrub`, 0 to 500, one decimal. 0 draws nothing and keeps the style.
2. **Style:** a button that shows the present style as a drawn line. It opens a menu of the six, each drawn, 160 by 20 points, with its name. Draw them with the engine: `Studio.linePreview(line, w, h)` gives a picture the way the Library's previews do; keep them, they never change.
3. **Dashes**, only for a style with dashes or when set: Line and Gap as two scrubs in widths of the line, and "More" for up to 8 numbers. **Shift** (`dash_at`).
4. **Ends:** three small buttons Round, Flat, Square. **Corners:** Round, Sharp, Flat. Icons drawn for this, with accessibility labels "Round ends" and so on.
5. **Start** and **End**, open lines only: None, Arrow, Open arrow, Dot, Bar, as drawn menus, and a button that swaps the two.
6. **Shown**, closed at first: From and To in percent, with one line of help: "Set To 0 here and 100 on a later key, and the line draws itself." Below it **Redraw every … frames**, off at first.

Fields that are as the style has them are shown in grey; a small reset beside a changed one takes it out of the file.

## Tests

- Engine: three lines with widths 2, 4 and 8, `times` 1.5; dashed on all, widths stay; `mixed`; a group with two lines and a picture; undo of a drag is one step; `null` removes a field and then `line`.
- A key inside a tween gets the look at that frame (156's baked widths).
- Window: draw a line, make it dashed, add an arrow at the end, picture. Select three, set the style to Pencil and change the width by dragging, picture. Draw another: it has the same style. "Shown" 0 on key 1 and 100 on key 12, pictures of frames 1, 6 and 12.
- The section at 1000 by 640 scrolls and is not cut off.

## Left out

The width graph (167), outlines' edge, sides and the Ink bottle (166), own brushes in the menu (174).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core lines` and `scripts/hidden.sh nsh test --target linux Line.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
