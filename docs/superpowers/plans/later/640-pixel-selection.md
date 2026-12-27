# Select, move, crop, copy and paste

<!-- dangle: depends=630 -->

Carries out rows M, Q, W, V and C of the table in `docs/design/pixel-art.md`.

**Goal:** choose some pixels by area, by lasso or by color, and move, copy, clear, turn or crop them. Every drawing tool stays inside the selection.

Read first: `crates/strobe-core/src/pixels/`, `src/pixels.tsx`, `src/commands.ts`.

## Files

New `crates/strobe-core/src/pixels/select.rs`; `pixels/mod.rs`; `pixels/history.rs`; `crates/strobe-core/tests/pixels.rs`; `src/pixels.tsx`; `src/pixels.ts`; `src/commands.ts`; `src/icons.tsx`.

## The selection

```rust
pub struct Mask { at: Rect, bits: Vec<bool> }   // only the rectangle around it
```

A pixel is selected or not; there are no half-selected pixels. No selection means everything. All tools of the earlier plans ask `allows(x, y)` before they set a pixel. The brush multiplies its cover by it.

Selecting is an undo step of its own kind (`Step::Selection { before, after }`), so Undo after a wrong lasso brings the old selection back. A selection is never saved in the file.

## Commands

`PixelTool` gains `area`, `lasso`, `by_color`, `move`, `crop`.

```json
{ "do": "select_all" }
{ "do": "select_none" }
{ "do": "select_other" }
{ "do": "select_area", "x": 2, "y": 2, "w": 8, "h": 8 }
{ "do": "nudge", "dx": 1, "dy": 0 }
{ "do": "clear" }
{ "do": "flip", "across": true }
{ "do": "turn", "quarter": 1 }
{ "do": "scale", "w": 32, "h": 32 }
{ "do": "crop", "x": 0, "y": 0, "w": 16, "h": 16 }
{ "do": "crop_to_content" }
{ "do": "copy" }, { "do": "cut" }, { "do": "paste" }
```

- **Area:** both corner pixels included; Shift adds to the selection, Alt takes away. Shift pressed after the drag began makes it square.
- **Lasso:** the pixels whose middle is inside the drawn line, counted even-odd, and the pixels the line itself goes through.
- **By color:** like fill, touching pixels within `near`; a switch **Everywhere** takes all. Shift and Alt add and take away, so "everywhere" is a switch here and not Shift.
- A click without a drag, with Area or Lasso, selects nothing (`select_none`).

## Moving

The first move **lifts** the pixels: they leave the picture and float above it as a `Bitmap` with a place. The hole is see-through. While floating, moves, flips, turns and scales change only the float, always from the pixels as they were lifted, so moving about costs nothing in quality. The float is put down when: a drawing tool is used, the selection changes, the file is saved, Escape or Enter is pressed. Saving writes the picture **as if** it was put down and keeps it floating.

- With no selection, Move takes everything that is not see-through.
- Moves are whole pixels. Shift keeps to one direction. Arrow keys move by 1, with Shift by 8. Alt and a drag leaves a copy behind.
- **Turn** by quarters and **flip** are exact. **Scale** takes the nearest pixel; the handles at the corners of the float do the same, Shift keeps the proportions. No free turning: it ruins pixel art, and the vector stage can turn a pixel layer.
- Lifting, all moves and putting down are one undo step while the same pixels float.

## Crop and size

The Crop tool shows a frame with eight handles over the picture, with what is outside darkened. Enter or a second press on the tool applies, Escape leaves. The frame may be larger than the picture; the new part is see-through. This is `Step::Size { before, after }`: a whole picture, packed. Properties, section **Picture**, gets **Width** and **Height** (they change the canvas, from the top left) and the button **Trim** (`crop_to_content`).

A picture used in scenes keeps its box there, so cropping it changes how it looks. When a scene uses this file, say after the crop: "3 scenes use this picture. Their boxes stay as they are." Use the function that counts uses for the Library (search `uses` in `strobe-core`; it comes with the library plans). If there is none, leave the message out.

## Copy and paste

Copy keeps the pixels in the engine for exact pasting between pictures, and puts a PNG on the system's clipboard with `Clipboard.writeImage`. Paste takes the engine's copy when the clipboard's picture is the one we put there (same size and same bytes), else the clipboard's picture. It floats in the middle of what is visible. A pasted picture larger than the canvas asks nothing; it floats, and the parts outside are lost when it is put down.

## In the window

- Tools: Move (V), Area (M), Lasso (Q), By color (W) come first, as in the mockup, then the drawing tools, then Crop (C).
- The selection's outline is a dashed line, black and white, that moves slowly (4 dashes a second); still when the system asks for less motion. It follows pixel edges exactly, holes included.
- Menu Edit: Cut, Copy, Paste, Clear, Select all (Ctrl+A), Select nothing (Ctrl+D), Select the rest (Ctrl+Shift+I), Flip left to right, Flip top to bottom, Turn right, Turn left. Delete clears the selected pixels.
- Properties, section **Selection**, only while there is one: X, Y, W, H.

## Tests

1. Lasso around a 5 by 5 square of pixels selects those 25 and no others.
2. A lasso in a figure of eight leaves the crossing area out, as even-odd says.
3. Fill, brush, gradient and a mirrored pencil change nothing outside a selection.
4. Lift, move by (3, 0), move back, put down: the picture is as before, and there is no undo step.
5. Scale a float from 8 to 16 and back to 8 before putting it down: as before.
6. Four quarter turns, two flips: as before.
7. Save while pixels float: the file has them in place, and moving on afterwards still leaves the first hole empty.
8. Crop to a larger frame and undo: the old size and pixels.
9. In the window: select, move with the arrows, copy, paste into a second picture. Look at a screenshot of the dashed line at 800%.

## Left out

Soft selections, free turning, bending, selections saved with the file.

Done when: `scripts/test.sh`
