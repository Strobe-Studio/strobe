# Groups, blend modes and pictures in the window
<!-- dangle: depends=075 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

People can use what 030 to 070 made: group, put inside, open and leave a holder, set opacity and blend mode, place a PNG. Window work, plus one small engine command.

Files: `src/studio.ts`, `src/commands.ts`, `src/properties.tsx`, `src/stage.tsx`, new `src/trail.tsx`, `ext/strobe-native/src/lib.rs`, `crates/strobe-core/src/project.rs`, `docs/design/window.md`, new `Groups.test.tsx`. Look first at how these files are built now: `Section`, `Scrub`, `Field` and `IconButton` in `src/ui.tsx` are the pieces to use.

## On the stage

- Send `clicks` and `deep` with a pointer press. The stage listens to `onTouchStart`, which has no click count. Count it there: a press within 400 ms and 4 points of the last one is the second click. `deep` is Ctrl (Cmd on a Mac).
- When `scene().into` is not empty, a bar over the stage shows where you are, as in the mockup's clip view (`docs/design/ui-mockup.html#clip`): `first-bounce › left arm`, small text, the last part bright, the others are buttons that go back to that level. Plan 110 adds clips to this same bar, so write it as `Trail({ parts })` in a file of its own, `src/trail.tsx`. (`src/footer.tsx` has a private `Trail` for a file's path. Leave that one, or name one of them differently.)
- Escape leaves one level when something is open, otherwise it clears the selection as today; it is bound at the end of `bindKeys` in `src/commands.ts`. Enter opens the one selected holder.

## Menus and shortcuts

Edit menu, and the same entries on a right click on the stage (which first picks what is under the pointer; use `ContextMenu` as `src/files.tsx` does):

| Entry | Keys | Command |
|---|---|---|
| Group | Ctrl+G | `group` |
| Ungroup | Ctrl+Shift+G | `ungroup` |
| Put inside | | `put_inside` |
| Take out | | `take_out` |
| Bring to front, Send to back | Ctrl+Shift+], Ctrl+Shift+[ | `order` |

"Bring to front" and "Send to back" are in the menu already (`front`, `back`) and only get keys. Each is greyed out by its `can...` flag. Add the keys to `docs/design/window.md`. Insert menu: Picture...

## Properties

Properties has the sections "Position and size" and "Fill and outline" today. For one selected shape, in this order, as in the mockup's right side:

- **Properties:** Name (a `Field`; empty shows the kind in grey), and a line with the kind ("Group of 3", "Rectangle, holds 2").
- **Position and size:** X, Y, W, H, turn, and slant, all `Scrub`. A small button "Flip" beside them.
- **Look:** Opacity (0 to 100 %) and Blend (a menu: Normal, Multiply, Screen, Overlay, Hard light, Darken, Lighten, Add, Subtract, Difference). For a group these are the group's own. Opacity moves here from "Fill and outline".

For several shapes: "3 shapes", then Look and the colours. A drag on a `Scrub` must be one undo step; look at how it commits today and keep that.

## Placing a picture

- `Studio.addPicture(from: string): string`: copies a PNG from anywhere on the computer into `library/`, with a name through `slug` and a number added when that name is taken, and answers with its path. A file that is already in the project is not copied. The engine part is `Project::bring(&self, from: &Path, folder: &str) -> Result<String, String>`; it copies bytes through a temporary file like `write` does, and never replaces a file.
- Then `add_shape` with kind `pixels` at the picture's own size, in the middle of the stage, or smaller to fit within 80 % of it. When exactly one shape with an outline is selected, ask nothing and place it beside as usual; "Put inside" is one step away.
- Three ways in: Insert > Picture..., dropping a PNG on the stage (`onFileDrop`), and dragging a PNG from the Files list. The Files list has no drag today, so skip the last one if it still has none, and say so.
- Another file type: "Only PNG pictures can be placed for now."

## Tests (`Groups.test.tsx`)

In a scene of its own: draw a rectangle and an ellipse over it, select both, Ctrl+G, see "Group of 2"; double click it, see the trail; press the scene's name in the trail; Ungroup; Put inside; set Blend to Multiply; undo five times. Never open the system's file dialog in a test. Drop a PNG that the test's project holds (`app.dropFiles("id:stage", [...])`; put a small one in `examples/first-bounce/library/` only if there is none and `strobe check` stays quiet). Pictures: `group.png`, `inside.png`, and one at 1000 by 640. Look at each: the trail must not cover the drawing, and Properties must not be cut off.

## Left out

The layer list (183), filters, tint fields for groups (110), painting on a picture.

## When you are done

- Quick check while working: `nsh check` and `scripts/hidden.sh nsh test --target linux Groups.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
