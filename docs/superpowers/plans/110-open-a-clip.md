# Opening a clip, going back, and an instance's properties
<!-- dangle: depends=100 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Double click an instance to edit its clip, see where you are, and go back. Properties shows an instance the way Flash did. It carries out the mockup's `#clip` view and "Opening one shows it alone, with a way back" in `docs/design/library.md`.

Files: `src/studio.ts`, `src/tabs.ts`, `src/trail.tsx` (from 080), `src/stage.tsx`, `src/properties.tsx`, `src/timeline.tsx`, `src/commands.ts`, `src/finder.tsx`, `src/footer.tsx`, `src/library.tsx`, `src/export.tsx`, `docs/design/window.md`; `crates/strobe-core/src/editor.rs` and `clips.rs` (small); new `Clip.test.tsx`.

## Opening and going back

- **Double click** on an instance with the Select tool, Enter with one selected, or the `open_clip` command in menus: the clip opens **as a tab of its own**, in the same pane, right after the tab it was opened from. A clip that is open already comes to the front. Groups still open in place, as in 070: the engine's answer says which it was, with a one-time `open: "library/Ball.clip.json"` in the state.
- The window remembers **where it was opened from**: `from: { path, name, frame, selected }` for each clip tab. The trail over the stage shows it: `first-bounce › Ball`, and through several clips `first-bounce › Dog › Ear`. Pressing an earlier part goes to that tab (opening it again if it was closed), to the frame it was on, with the instance selected. An open group inside the clip comes after it: `first-bounce › Ball › Group`.
- A clip opened from the Library or the Files list has no trail except its own name, and gets none until it is opened from a scene.
- Escape with nothing selected and no group open goes back one step in the trail.
- Clip tabs have the mockup's clip icon and the name without its ending. Saving, unsaved dots, closing and side by side work as for scenes; 050 made one function in `src/studio.ts` for "a drawing"; check that the footer's facts, Play and the export dialog count clips too.

A clip without a background shows on `#232326`, as in the mockup, with a thin line around its size and a small cross in its middle. The scene is not shown behind it.

While a clip is in front, Play plays the clip, in a loop as long as the loop switch in the timeline is on. In the timeline's header, where a scene shows its seconds, a clip says "Loops on its own", for a clip with a label `up` "Button".

## Making one

Edit > Turn into a clip..., Ctrl+Alt+K, and in the right click menu: a small box (built like `NameDialog` in `src/finder.tsx`) asks for the name (the shape's name or "Clip 1" is filled in and selected), Enter makes it. Errors such as a taken name show in the box, which stays open. The state's `note` from `make_clip` shows where messages show. The Library's empty text (100) becomes "Select a drawing and choose Turn into a clip (Ctrl+Alt+K), or drop pictures here."

## Properties of an instance

As the mockup's `#scene`:

- **Properties:** Name; Plays: "On its own", "With the timeline", "One frame"; From frame (`first`; for "One frame" it is called Frame, with ◂ ▸ beside it, good for mouths); Repeat (a check, off means `once`). When the clip has labels, a menu of them beside the frame number.
- **Clip:** its name, and buttons Swap and Open. Swap opens a list of the library's clips with their kind, searchable, and clips that would make a loop greyed out.
- **Position and size:** as for shapes (080).
- **Colour effect** (closed at first, its title says "None" or what is set): None, Tint (colour and amount: `tint`, `tinted`), Brightness (from -100 to 100 %: a `tone` of `[k, k, k, 0, 0, 0]` when darker, `[1 - k, 1 - k, 1 - k, k, k, k]` when lighter), Alpha (`opacity`). Add `tint`, `tinted` and `tone` to `Command::Style`, for instances, groups, art and pictures.
- Break apart in the Edit menu, Ctrl+Alt+B.

With nothing selected in a clip, Properties shows the clip: size, frames, frames a second, labels (a small list to add, rename, remove). Changing the size asks nothing and moves nothing. No command does this yet: add `{"do":"set_size","size":[120,120]}`, with undo, and put `size` in the state. `sizeOf` in `src/studio.ts` keeps what it read from the file, so the footer and the export dialog take the size of the open drawing from the state.

## Tests (`Clip.test.tsx`)

In a scene of its own: draw an ellipse, Ctrl+Alt+K, name it "Test ball"; Properties says "Graphic" and the name; double click it; the trail reads the scene's name and "Test ball"; draw a small ellipse in it; go back with the trail; both ellipses show in the scene (picture); set Tint to half blue; Break apart; undo. Then side by side: the scene left, the clip right. Pictures of both views, and compare them with the mockup's.

## Left out

Settings in Properties (120), filters, showing the scene behind the clip, button states that react.

## When you are done

- Quick check while working: `nsh check` and `scripts/hidden.sh nsh test --target linux Clip.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
