# Editing groups and shapes inside shapes
<!-- dangle: depends=060 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe-core` can group, ungroup, put shapes inside another, go into a holder and edit what is there. No window changes except types; 080 does the window. It carries out "Layers, groups and masks" in `docs/design/library.md`.

Files: `crates/strobe-player/src/format.rs` (`bounds` only); `crates/strobe-core/src/editor.rs`, new `nested.rs`, `lib.rs`, new `tests/groups.rs`; `src/studio.ts` (only the `SceneState` type).

`editor.rs` is large. Put the new commands' work in `nested.rs` as `impl Editor` (make the fields it needs `pub(crate)`), and leave a line for each in `apply`.

## Being inside something

`Editor` gets `into: Vec<String>`: the ids of the holders that are open, outermost first, all on the current layer. Selected ids are always shapes in the innermost one.

- `shapes()` gives the shapes of the innermost open holder on this frame (after the tween), and `drawing()` the same list to change, making a key first as today.
- `fn space(&self) -> Transform`: from the innermost holder's inside to the scene, the `content()` of each open holder combined.
- **All existing pointer code works in inside coordinates.** In `pointer`, take `p` back through `space()` and divide `unit` by its scale (the square root of the determinant), then go on as before. Drawing a new shape while inside a holder puts it in the holder.
- `tidy()` shortens `into` to holders that exist on this frame. A change of layer clears it; a change of tool keeps it.
- `hits` looks inside: a group is hit when one of its shapes is; a clipping holder when its own fill or outline is, or a shape inside at a point that is within the outline.

Selecting:

| Pointer | Does |
|---|---|
| Click | Picks the outermost thing under the pointer, within the open holder. |
| Double click (`clicks: 2`) on something that holds shapes | Opens it and picks the shape under the pointer. |
| Click where nothing of the open holder is | Closes one level and picks what is there. |
| `deep: true` (Ctrl held) | Opens every holder on the way and picks the innermost shape. |

`Command::Pointer` gets `#[serde(default)] clicks: u8` and `#[serde(default)] deep: bool`.

## Commands

| Command | Does |
|---|---|
| `{"do":"group"}` | Puts the selected shapes (one or more) in a new group where the frontmost of them was. |
| `{"do":"ungroup"}` | Puts what each selected group or holder has inside in its place, right in front of it, and removes groups. A clipping shape stays and lets go of its contents. |
| `{"do":"put_inside"}` | Two or more selected: all but the one furthest back go inside that one, in the same order. Not into a group's place: when the back one is a group they join it. Error for a picture, a clip or an open line: "This shape has no outline to hold others." |
| `{"do":"take_out"}` | Inside a holder: the selected shapes move out, right in front of it. |
| `{"do":"enter","id":"..."}`, `{"do":"leave"}` | Open a holder by id; close one level. Not undo steps. |
| `{"do":"place", ...}` | Also takes `skew`, `flip` (true or false) and `pivot` (two numbers, or `null` for the middle). |
| `{"do":"style", ...}` | Also takes `blend`. Colours on a selected group go to every shape in it that has that part (fill or outline). |
| `{"do":"name","name":"..."}` | Names the one selected shape, in every key of the layer that has its id. Empty removes it. |

**Nothing may move on screen** when shapes change holder. Going in: the new placing is `shape.placing(size).then(holder.content().inverse())`. Coming out: `shape.placing(size).then(holder.content())`. Apply it with `set_placing` from 030, keep an outline's width right by multiplying `width` with the change of scale, and give shapes that hold others a `view` first. Leaving a see-through group multiplies the group's opacity into its shapes.

**Grouping changes every key it can.** A tween matches only shapes with the same holder, so a group in one key alone would break the movement. `group`, `ungroup`, `put_inside` and `take_out` go through all keys of the current layer in which every one of the shapes is present in the same holder, using the same new group id in each. A key where one is missing stays as it is. The frame does not need a key of its own.

A group's box is the box around its shapes' outlines when it is made (new `Shape::bounds()` in the player's `format.rs`: the box around `path()`, curves and turned corners included, outline width not). After a command or at the end of a drag that changes something inside a group, `refit` the groups around it with `reframe`, so its handles fit. Not during a drag. A holder with an outline is not refitted. A group whose last shape is deleted goes too. It is all one undo step.

`new_id` must count ids at every depth. `order` works within the open holder. `delete` too.

## Handles

The turning point (`pivot`) is shown as a small circle for the one selected shape. Add `Handle::Pivot`: dragging it sets `pivot` and moves the box so the drawing stays where it is; near the middle or a corner (within `GRAB`) it snaps there; the exact middle clears the field. Turning goes around it (today around `center()`). Resizing goes through the inverse of the shape's `placing([w, h])`, not only its turn, so a slanted or flipped shape follows the pointer too, and the opposite side stays still, also with a pivot. While inside a holder, draw the outlines of the open holders thin and grey, and everything outside the innermost one at half strength: draw the scene, then a layer of `#17181c80`, then the open holder's shapes again with its clip.

## The state for the window

Add to `state()` and to `SceneState`: `into: { id, name }[]` (name, or "Group", "Rectangle" and so on); in `shape`: `id, kind, name, skew, flip, pivot, blend, holds` (how many shapes are inside); `canGroup, canUngroup, canPutInside, canTakeOut`.

## Tests (`tests/groups.rs`)

- Two shapes on two keys with a tween: `group` once; both keys have the same group id; the shapes shown halfway are where they were. `undo` gives back the first scene exactly.
- Group, turn 30 degrees, `ungroup`: every corner of every shape is within 0.05 of where it was. The same with a stretched group that holds a turned shape.
- `put_inside` then `take_out` gives the same picture; ids are kept.
- Double click opens; drawing a rectangle there puts it inside; clicking empty space leaves.
- Moving a shape inside a group refits the group, and one `undo` takes back both.
- Dragging the pivot does not move any corner. Turning by 90 around `[0,0]` keeps the top left corner.
- A frame where the holder does not exist closes it.

## Left out

Buttons and menus (080), copy and paste (075), grouping over several layers (the error says: "Select shapes on one layer.").

## When you are done

- Quick check while working: `cargo test -q -p strobe-core`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
