# Layers in the timeline
<!-- dangle: depends=180 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The timeline shows folders, masks, locks and eyes, and layers are arranged by dragging. The format and commands are done in 180. It carries out the timeline of the mockup (`#scene`) and "Layers live in the timeline" in `docs/plan.md`.

Files: `src/timeline.tsx`, new `src/layers.tsx`, `src/studio.ts`, `src/properties.tsx`, `src/commands.ts`, `src/tabs.ts`, `src/icons.tsx`, `docs/design/window.md`, new `Layers.test.tsx`. No Rust, unless a test shows a fault in 180.

## A layer's row

The rows stand topmost layer first, as now. From left to right in the part with the names:

- An indent of 14 points for each folder around it.
- For a folder: an arrow to close and open it. Closed folders are remembered by the window for each file (through `Saved` in `src/tabs.ts`), not in the file.
- An icon: layer, folder, or mask. The layers a mask clips have a thin line at their left, from the mask down to the last of them.
- The name. Double click, or Enter on the chosen row, to rename in place; Enter keeps, Escape drops.
- An eye and a lock. They show on hover and whenever they are not in their usual state. When a folder around the layer hides or locks it, its own sign is grey (`hiddenBy`, `lockedBy`).

The chosen layer is marked over the full width, as now. A folder's row in the frames part shows thin grey bars where any layer in it has drawings, and nothing can be dragged there. When a folder is closed this is all one sees of it.

Rows keep their height. Many layers scroll, and the frame numbers stay at the top (today they scroll away with the rows); names and frames scroll up and down together. The list must stay quick with 200 layers: draw only the rows in view.

## Dragging

Drag a row by its name. A line shows where it will land; over the middle of a folder's row the folder lights up, and the layer goes in at the top. How far right the pointer is chooses the folder when several end at the same place. Escape ends the drag. It sends one `move_layer`. Remember that the file lists layers back to front and the screen front to back: write the translation as one plain function `landing(rows, index, indent)` → `{ in, above }` in `src/layers.tsx` and test it without a window.

Ctrl+click and Shift+click choose several rows, for the menu only.

## Menu and buttons

- New layer and Remove the layer stand beside the word Layers today. New folder joins them there; do not add a second row under the names.
- Right click on a row: Rename, Duplicate, Put in a folder, Take the folder apart, Mask, Hide, Lock, Hide the others, Delete. "Mask" on a layer in no folder first puts it and the layer below it in a new folder, since a mask outside a folder clips everything; that is two commands, so check that one undo takes both back, and if not, give `folder_layers` in Rust an optional `"mask": "layer-4"`.
- Alt+click on an eye hides all others; again brings back what was there before.
- Shortcuts: Ctrl+Shift+N new layer (Insert > Layer, id `layer`, is there already). New folder goes below it in the Insert menu. The rest only on the right click, since the menu has no submenus.
- Deleting a folder with layers in it asks nothing; undo brings it back.

## Properties of a layer

After pressing a layer's name, with nothing selected on the stage, Properties shows a section "Layer": Name, Opacity (`Scrub`, 0 to 100 %), Blend (a menu with the 10 modes of 020, by their usual names), Mask (a check). For a folder without Mask. Selecting a shape or pressing the stage's empty ground goes back to what was there.

## Tests

- `landing`: before, after and into; the end of nested folders with three indents; onto itself and into its own folder's inside gives nothing.
- Window, in a scene of its own: make three layers, put two in a folder, drag the third in, close the folder, hide it, see the stage go empty, undo all. Draw a circle on the top layer of the folder and make it a mask: picture. Rename with the keyboard only.
- A picture with 30 layers and nested folders at 1000 by 640: names and frames line up.
- The timeline tests in `App.test.tsx` still pass: keys, frames, tweens. They find layers by `Layer X`, `Hide X` and `Lock X`; keep those labels.

## Left out

Marks (185), sound rows, colours for layers, several rows dragged at once.

## When you are done

- Quick check while working: `nsh check` and `scripts/hidden.sh nsh test --target linux Layers.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
