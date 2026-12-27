# Paint on a pixel layer where it is

<!-- dangle: depends=680 -->

Carries out the second half of "What opens" in `docs/design/pixel-art.md` and "Pixel layers" in `docs/design/library.md`.

**Goal:** a pixel layer inside a vector shape is painted on the vector stage, in place, turned and cut off by the shape's outline as it will look in the end.

Read first: `docs/design/library.md`, `crates/strobe-core/src/editor.rs` (how a shape inside another is found and entered), `crates/strobe-core/src/pixels/`, `src/stage.tsx`, `src/tools.tsx`, `ext/strobe-native/src/stage.rs`, and how pictures reach the painter (search `Kind::Pixels`).

## What the user does

- Selects a pixel layer and presses Enter, double presses it, or takes the Brush while it is selected. Or selects a vector shape and chooses Insert, **Pixel layer inside**: it makes one the size of the shape and starts painting.
- The tools at the left become the pixel tools. The rest of the scene stays visible at 40%, the shape and what is in it at full strength. A bar over the stage says **Painting on Shading, inside Ball** with **Done**. Escape or Done goes back to the vector tools.
- What is painted beyond the outline is kept in the picture but not shown, as in Affinity.

## Which engine does what

The PNG is opened as a `PixelEditor` in `Bitmaps`, the same object as when it is open in a tab. Both show the same pixels, have one undo list, and are saved once. Undo while painting undoes pixels; after Done it undoes the scene. Undo never does both.

`Editor` gets:

```rust
/// From the stage's point to the pixel of the layer being painted, through every group and clip around it.
pub fn to_pixel(&self, view: [f32; 2], w: f32, h: f32) -> Option<[f32; 2]>;
Command::Paint { id: Option<String> }        // starts, or ends with null
Command::PixelLayerInside { size: Option<[u32; 2]> }
```

- `to_pixel` is the inverse of the exact transform the painter uses for that shape (place, turn, slant, flip, all parents, `cell`). Take it from one function that `paint.rs` and `editor.rs` share. Do not write it twice.
- The stage sends pointers to `run_pixels` with the point from `to_pixel`. Tip sizes are in pixels of the picture, so the circle under the pointer is drawn through the forward transform and can be an ellipse.
- `state()` gets `"painting": { "id", "path", "name", "inside" } | null`.

## A new pixel layer

- File: `library/<scene>-<shape id>.png`, or with the shape's name if shapes have names by now. Never over an existing file.
- Size: the shape's box at the scale the scene has at its full size, times 2, at most 2048 on the longer side. **Resolution** in Properties shows it: "128 by 96, 2 pixels for each unit" and can be changed; changing resamples the picture as one undo step, nearest for pictures up to 256, smooth above.
- The box of the layer is the box of the shape. When the shape is moved, turned or tweened, the layer goes along because it is inside.
- When the stage or the final size enlarges the pixels by more than 1.5 and **Whole pixels** is off, Properties says "These pixels are enlarged 2.4 times and will look soft." with **More pixels**.

## Frames

If the picture has frames and the layer shows one `cell`, painting goes to that cell. A key on the timeline that shows the same picture as the key before it is the **same drawing**: painting on it changes both. Properties says "Shown on 3 keyframes" with **Make this one its own**, which adds a frame to the picture (or copies the PNG when it has no frames) and points this key at it.

## Drawing on the graphics card

Since plan 040, `Library.pictures` holds finished `Arc<Picture>` with smaller copies, and `Board` keeps a texture for each by the `Arc`'s address. A new `Picture` for every stroke point would upload everything each time. So give `Picture` a number `id` that stays the same while it is painted and a `version`, let `Board` look textures up by `id`, and pass it the changed rectangle, multiplied by alpha, from `take_changed()`; only that part is uploaded. The smaller copies are made anew for that rectangle at the end of the stroke; until then the full picture is sampled. The picture on the stage must be the same one that `strobe render` draws from the saved file: there is no second drawing path for painting.

## What must keep working

- A PNG changed by another program while it is painted on: the same question as in a tab.
- The same picture in two shapes: both change at once.
- Closing the scene's tab while painting: ends the painting, saves both.
- Locked and hidden layers refuse, in the words scenes already use.
- A shape with no size, or turned so that it cannot be inverted: "This is too flat to paint on."

## Tests

1. For a layer turned by 30 degrees inside a group that is scaled by 2, slanted and flipped: `to_pixel` of where the painter puts pixel (5, 7) gives (5, 7), within 0.01. Try 200 random transforms.
2. `pixel_layer_inside` makes the file, the shape and one undo step; undo takes the shape away and leaves the file (say so in the test's comment: files are not removed by undo; `strobe check` lists unused pictures if it does so by now).
3. A stroke that starts inside and ends outside the outline: the file has both ends, the rendered frame only the part inside.
4. The same picture open in a tab and painted on the stage: one undo list, one save.
5. **Make this one its own**: painting on key 2 leaves key 1 as it was.
6. In the window: draw an ellipse, add a pixel layer inside, paint shading with the brush, press Done, play. Look at screenshots during and after; compare with a rendered frame of `strobe render`.

Add to the template's drawing skill: hand-painted shading is a `pixels` shape in the `inside` list, with an example of the JSON.

## Left out

Painting straight onto a vector shape without a pixel layer, painting on SVG art, masks painted by hand.

Done when: `scripts/test.sh`
