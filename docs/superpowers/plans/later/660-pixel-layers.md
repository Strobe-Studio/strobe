# Layers in a picture

<!-- dangle: depends=650 -->

Carries out "The files" of `docs/design/pixel-art.md` for layers. Frames follow in plan 670; the file has them from the start, so nothing has to be converted.

**Goal:** a picture can have layers. A PNG has none, so they are kept beside it, as ordinary PNG files.

Read first: `docs/design/pixel-art.md`, `crates/strobe-core/src/pixels/`, `src/timeline.tsx` (how layers look and are named, hidden, locked and moved there), `crates/strobe-core/src/check.rs`.

## The files

```
library/ball.png                 all layers together
library/ball.pixels.json
library/ball.pixels/layer-1.png
library/ball.pixels/layer-2.png
```

```json
{ "strobe": 1, "size": [16, 16], "columns": 1, "fps": 12,
  "frames": [{}],
  "layers": [
    { "id": "layer-1", "name": "Body", "src": "library/ball.pixels/layer-1.png", "keys": [1] },
    { "id": "layer-2", "name": "Shine", "src": "library/ball.pixels/layer-2.png", "keys": [1], "opacity": 0.8, "blend": "multiply", "hidden": true, "locked": true }
  ] }
```

New `crates/strobe-core/src/pixels/file.rs` with `PixelFile`, serde, `deny_unknown_fields`, defaults left out when writing, one layer to a line. Rules checked on reading: ids differ; `keys` are sorted, not empty, start at 1 and stay within `frames`; `size` times cells is the size of each PNG; `src` lies in the folder named after the picture; at most 64 layers. Optional fields: `palette`, `tags`.

- A plain PNG opens as one layer, "Layer 1". As long as there is one visible layer at full strength and one frame, saving writes only the PNG.
- Adding a second layer makes the other files at the next save. Going back to one keeps them; **Flatten** (Edit menu) joins all layers and removes them, as one undo step. The files go only when the picture is saved.
- **Order of writing:** layers first, then the `.json`, then the sheet last. The `.json` holds `"sheet"`, a hash of the sheet's pixels it belongs to (FNV-1a, 64 bit, in hex, written by us). When opening finds another sheet than the hash says, somebody else changed it.
- Then the bar at the top asks: "ball.png was changed outside, and it has layers." **Add their picture as a layer** or **Write ours over it**.
- When a layer's PNG is missing, open with an empty one and say which.

## Engine

`PixelEditor` holds a list of layers, each with a `Bitmap`. The picture shown and saved as the sheet is worked out from them, only for the rectangle that changed. Mixing: the same formula as the brush's, with the layer's opacity, whole numbers. Blend modes are the ones scenes have (search `blend` in `crates/strobe-player/src/format.rs`; use the same names and the same formulas).

A stroke, a fill and a move act on the current layer. Fill and select by color look at the current layer; the switch **All layers** makes them look at the picture as shown. Picking a color always looks at the picture as shown.

Undo: `Step` gets the layer's id; new kinds: layer added, removed (with its pixels packed), moved, changed. Several strokes on different layers undo in the order they were made and bring that layer to the front of the list.

```json
{ "do": "layer", "id": "layer-2" }
{ "do": "layer_add", "name": "Shine" }
{ "do": "layer_copy", "id": "layer-1" }
{ "do": "layer_remove", "id": "layer-2" }
{ "do": "layer_set", "id": "layer-2", "name": "Shine", "hidden": false, "locked": false, "opacity": 0.8, "blend": "multiply" }
{ "do": "layer_move", "id": "layer-2", "to": 0 }
{ "do": "layer_join", "id": "layer-2" }
{ "do": "flatten" }
```

`layer_join` puts a layer onto the one under it. Drawing on a hidden or locked layer gives the same words as in a scene: "\"Shine\" is locked. Unlock it to draw on it."

## The rest of Strobe

- `kind()` calls `*.pixels.json` `pixels`. `Project::files()` leaves out that file and everything in the folder `*.pixels/` when the PNG beside them exists; when it does not, they are shown, so nothing can get lost.
- `strobe check` knows these files: a `.pixels.json` that does not load, a missing layer, and one with no PNG beside it are findings.
- Renaming and moving a PNG in Files takes the others along, if Files can rename by now.
- Publishing leaves them out by itself, because no scene names them. Look at how the pack is made (plans 400 to 590) and add a test there only if it packs whole folders.

## In the window

A strip under the picture, as in the mockup, lists the layers, the front one on top: name, eye, lock. It uses the row parts of `src/timeline.tsx`; move what both need into `src/ui.tsx`. It is there once a picture has two layers, or after View, Layers and frames. Double press renames, dragging reorders, the menu on a row has Copy, Join with the one below, Remove. **+** at the left adds one. Opacity and blend mode of the current layer are in Properties, section **Layer**.

## For agents

Add a section "Pictures with layers" to the template's drawing skill: the three files, that `ball.png` is written by Strobe, and to change a layer's PNG and not the sheet. Agents without the app need the sheet rebuilt, so add `strobe flatten library/ball.png` to `crates/strobe-cli/src/main.rs`: it writes the sheet and the hash from the layers.

## Tests

1. A two-layer picture is saved, opened, and equals itself. Its text is the same after a second save.
2. One layer again after `flatten` and save: only the PNG is left.
3. The sheet changed outside: the question comes; each answer does what it says.
4. Two layers with opacity 0.5 and each blend mode give the same colors as the same two pictures drawn in a scene, within 2 steps of 255 (use the test camera of `strobe-cli`'s `render`; skip with a message when there is no graphics card).
5. Remove a layer, undo: name, place, pixels are back.
6. `strobe check` on the example prints nothing; with a layer deleted it names it.
7. In the window: add a layer, draw, hide it. Look at the screenshot.

## Left out

Frames, groups of layers, masks, layers that change the ones below.

Done when: `scripts/test.sh`
