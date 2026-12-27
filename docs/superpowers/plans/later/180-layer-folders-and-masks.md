# Layers: folders, order, masks, opacity and blend modes
<!-- dangle: depends=175 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Layers can go in folders, be moved, have an opacity and a blend mode, and act as a mask. This plan does the format, the drawing and the commands. The timeline that shows them is 183. It carries out "Layers live in the timeline" in `docs/plan.md`.

Files: `crates/strobe-player/src/format.rs`, new `layers.rs`, `paint.rs`, `lib.rs`; `crates/strobe-core/src/editor.rs`, new `layers.rs`, new `tests/layers.rs`; `src/studio.ts` (types); the template's `scenes` skill.

## The format

The list of layers stays flat, back to front. A folder is a layer without drawings, and stands **right after** the layers that are in it, so it is above them in the timeline:

```json
"layers": [
{"id": "layer-1", "name": "Background", "keys": [ ... ]},
{"id": "layer-3", "name": "Water", "in": "layer-5", "keys": [ ... ]},
{"id": "layer-4", "name": "Glass", "in": "layer-5", "mask": true, "keys": [ ... ]},
{"id": "layer-5", "name": "Bottle", "folder": true, "opacity": 0.8, "blend": "multiply", "keys": []}
]
```

| Field | Meaning |
|---|---|
| `folder` | It holds other layers. `keys` must be there and empty. |
| `in` | The id of the folder this layer or folder is directly in. |
| `mask` | Its drawings are not seen. The other layers in the same folder show only where its shapes are. With no folder: all other layers that are in no folder. |
| `opacity`, `blend` | Of the layer or folder as a whole, as one picture. Left out: 1 and `normal`. |

- A hidden folder hides all that is in it, a locked one locks it. A hidden mask does not mask.
- On a frame where a mask layer shows nothing, nothing in its folder is seen, as in Flash.
- Several masks in one folder: a thing must be within all of them.
- What masks is the shapes' fills and outlines, lines with their styles and changing width as well (`line`, 156). An outline inside the edge (166) adds nothing; one outside adds the line with twice its width. How see-through they are does not matter. Pictures mask with their box, clips with the shapes on their current frame.

Checks: `in` names a folder that exists; no folder in itself; the layers of a folder come right before it with nothing else between; a folder has no keys and is not a mask. The messages say how to fix it: "Layer \"Water\" is in the folder \"Bottle\", so it must stand right before it." At most 16 folders deep. All fields are left out when unused; `VERSION` stays 1. `to_text` builds a layer's line by hand, so add them there, after `name`, in the order above.

## The player: `layers.rs`

```rust
/// The layers as a tree, back to front. Only what is visible.
pub struct Branch<'a> { pub layer: &'a Layer, pub inside: Vec<Branch<'a>> }
pub fn tree(layers: &[Layer]) -> Vec<Branch<'_>>
```

`Painter::scene`, clips in clips, and pointer hits all go through the tree. For the branches of one folder: first each mask, `clip(|p| draw its shapes as outlines)`; then the other branches; then as many `unclip`. A branch with `opacity` under 1 or a `blend` is wrapped in `push` / `pop`, inside the clip. Drawing for a mask must add triangles only: write `fn silhouette(&mut self, s: &Shape)`, which goes into groups and clips and never calls `clip` or `push` (a clipping holder gives its own outline). A scene without folders and masks must take the same steps as before.

The other uses of `scene.layers.iter()` keep working, since the list is flat; a folder simply has no keys. Look at each use of `.hidden` and `.locked`: they must ask `fn hidden(layers, id)` and `fn locked(layers, id)`, which look at the folders around too.

## Commands

| Command | Does |
|---|---|
| `{"do":"add_layer"}` | As today, above the current layer and in the same folder. With `"folder": true`: an empty folder. |
| `{"do":"folder_layers","layers":["layer-3","layer-4"]}` | Puts these in a new folder where the topmost of them was. |
| `{"do":"move_layer","layer":"...","in":"layer-5","above":"layer-3"}` | Moves a layer, or a folder with everything in it. `in` left out: in no folder. `above` left out: to the back of that folder. |
| `{"do":"unfolder","layer":"..."}` | Removes a folder and keeps its layers. |
| `{"do":"layer_flags", ...}` | Also takes `mask`, `opacity`, `blend`. |
| `{"do":"remove_layer"}` | On a folder, removes everything in it. The scene keeps at least one layer that can be drawn on. |
| `{"do":"copy_layer","layer":"..."}` | A copy right above, with a new id and the name "Ball copy". Shape ids may stay: they only have to be unique in a key. |

`set_layer` on a folder is allowed, so it can be renamed and have its opacity set. Drawing on it answers "Bottle is a folder. Pick a layer in it to draw on." `fn at()` and `shapes()` must cope with a layer that has no keys. Every command is one undo step.

The state's layers get `folder, in, mask, opacity, blend, depth`, and `hiddenBy` and `lockedBy` (true when a folder around it is).

## Tests

- Round trip of the example. Each check's message. Old scenes save the same.
- `tree` on two folders in a folder; a hidden folder.
- `strobe-gpu/tests/picture.rs`: a circle on a mask layer over a red square shows red in the circle only, while a layer outside the folder is not masked; an empty mask shows nothing; a folder at opacity 0.5 with two overlapping squares is one even colour.
- Commands: move a folder into another and back gives the same scene; moving a folder into itself is an error; undo after each.
- `strobe render` of a scene like the bottle, and look at it.

## The guide for agents

In the `scenes` skill, under Layers and keys: folders with the example, the order rule, `mask`, `opacity`, `blend`.

## Left out

The timeline's look and dragging (183), soft masks, guide layers and motion paths, the mark Reference (185).

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
