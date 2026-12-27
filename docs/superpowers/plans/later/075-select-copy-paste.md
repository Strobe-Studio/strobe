# Select several, copy and paste
<!-- dangle: depends=070 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Strobe has no way to select by dragging a box, and no copy and paste. Both are needed before clips and groups are worth using. Small and complete: engine and window.

Files: `crates/strobe-core/src/editor.rs`, new `clipboard.rs`, `lib.rs`, new `tests/clipboard.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, `src/stage.tsx`, `src/commands.ts` (menus and shortcuts), `docs/design/window.md` (the shortcut table), new `Select.test.tsx`.

## Selecting with a box

With the Select tool, pressing where nothing is and dragging draws a thin blue box (1 pixel line, fill `#4c9dff22`). On release, every shape of the current layer (or the open holder) whose bounds touch the box is selected; with Shift they join what was selected. A press without a drag clears the selection, as today. It is a new `Drag::Box { from, to }`; the state's `dragging` is true meanwhile. Not an undo step.

`{"do":"select_all"}` selects all shapes of the current layer or open holder on this frame.

## Copy and paste

The clipboard is text, so it works between windows, projects and agents:

```json
{"strobe":"shapes","shapes":[{"id":"shape-3","kind":"rect","x":10,"y":10,"w":80,"h":40,"fill":"#ff8800"}]}
```

- The state cannot carry it, so add `pub fn copied(&self) -> Option<String>` on `Editor` (the selected shapes, with `placing` taken to the scene's coordinates when inside a holder) and a native function `Studio.copied()`. Copying a shape that a tween is showing copies what is seen.
- `{"do":"paste","text":"...","here":false}` reads that text, checks each shape, gives new ids at every depth, adds them in front on the current layer or in the open holder, and selects them. They land 16 units right and down of where they were, or exactly there when `here` is true or when the frame is not the one they were copied from. Other text is ignored without an error message.
- `{"do":"duplicate"}` is copy and paste in one step without touching the clipboard.
- Pasting a clip instance whose file this project does not have: "This project has no library/Ball.clip.json. Copy the file first."
- Same ids on purpose: `{"do":"paste", "keep_ids":true}` keeps an id when no shape in this key has it. The window uses it when pasting on another frame of the same layer, so the pasted shape and the first one tween.

In the window use nsh's `Clipboard`, as `src/files.tsx` does. Menu Edit: Cut Ctrl+X, Copy Ctrl+C, Paste Ctrl+V, Paste in place Ctrl+Shift+V, Duplicate Ctrl+D, Select all Ctrl+A. These act on shapes only when a drawing is in front and no text field has the focus; in a text field and in documents they stay the system's own. `bindKeys` in `src/commands.ts` binds every shortcut with a `+` also while someone writes, except three ids it names. Replace that list by a field on `Command`, `inText?: false` ("left to the text while one has the cursor"), and give it to those three and to the six here. Later plans use it. Add them to the table in `docs/design/window.md`.

## Tests

- Engine: a box selects two of three shapes; Shift adds; copy, paste, undo; pasting inside a turned group lands where the shape was seen; ids are new at every depth; pasting on frame 20 with `keep_ids` and then a tween moves the shape halfway on frame 10; broken text changes nothing.
- Window (`Select.test.tsx`): in a scene of its own (`New scene`, the way `App.test.tsx` does it) draw two shapes, drag a box around both, see "2 shapes" (Properties and the footer both count them), Ctrl+D, see that Undo is possible, take a picture.

## Left out

Copying frames and layers (183), dragging a copy with Alt, aligning, lasso.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Select.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
