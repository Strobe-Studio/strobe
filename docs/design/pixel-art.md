# Pixel art

What steps 600 to 690 build. The picture is `ui-mockup.html#pixel`. Where the two differ, this file wins.

## What opens

A PNG opens with the pixel tools. So does a pixel layer inside a vector shape, painted on in place on the vector stage. Both use the same engine, tools and undo; only the way the pointer is turned into a pixel differs.

Other pictures (JPG, WebP, GIF) open to look at, with **Make a PNG to draw on**, which writes a copy beside them.

## The files

A PNG has no layers and no frames. A picture that needs neither stays one plain PNG and nothing else.

The first time a second layer or a second frame is added, two things appear beside it:

```
library/ball.png                  the finished picture, or a sheet with one cell for each frame
library/ball.pixels.json          size, frames, layers, palette
library/ball.pixels/walk.png      one layer, in the same cells as the sheet
library/ball.pixels/shine.png
```

```json
{ "strobe": 1, "size": [16, 16], "columns": 4, "fps": 12, "palette": "library/ball.gpl",
  "frames": [{ "hold": 2 }, {}, { "hold": 2 }, {}],
  "tags": [{ "name": "walk", "from": 1, "to": 4 }],
  "layers": [
    { "id": "layer-1", "name": "Walk", "src": "library/ball.pixels/walk.png", "keys": [1, 2, 3, 4] },
    { "id": "layer-2", "name": "Shine", "src": "library/ball.pixels/shine.png", "keys": [1], "opacity": 0.8 }
  ] }
```

- **Every file is an ordinary PNG or JSON.** Any other program and any agent can read all of them.
- **Scenes and finished games use only the sheet.** Strobe writes it again on every save. The rest is never exported.
- Frames count from 1 and the first layer is at the back, as in a scene. A frame lasts `hold` ticks at `fps`; 1 is left out.
- `keys` are the frames a layer has a drawing of its own on. In between, the last one holds, as on the Flash timeline.
- A layer's PNG has the same cells as the sheet. Cells without a key are empty, and a PNG stores empty cells in almost nothing.
- If someone else changes the sheet while there are layers, Strobe asks: **Add their picture as a new layer**, or **Write ours over it**.
- In the window the three are one item, `ball.png`. Files hides `ball.pixels.json` and the folder.

## Pixels stay pixels

- Pixels are square and shown sharp at every zoom: nearest neighbour, whole steps (100, 200, 300% …) and never blurred.
- Everything a tool places lands on whole pixels: strokes, shapes, moved selections, pasted pictures.
- Pixels are 8 bits each of red, green, blue and see-through, not multiplied by the see-through part. Full see-through is always stored as 0 0 0 0, so files do not differ for no reason.
- In a scene, a pixel layer has a **Whole pixels** setting. Its position is rounded to its own pixel size while it is drawn; the stored numbers and the tween stay exact, so nothing drifts.
- Turning and odd sizes make uneven pixels. The editor allows it and says so once under Properties.

## Tools

| Key | Tool | Notes |
|---|---|---|
| N | Pencil | Hard square pixels, 1 to 64. Corners on a 1 pixel line are cleaned while drawing (**Clean lines**). |
| B | Brush | Round, soft or hard edge, pressure for size and strength. For painting; not for pixel art. |
| E | Eraser | The pencil's or the brush's tip, whichever was used last. A pen's eraser end erases by itself. |
| G | Fill | Touching pixels of one colour, or all of them with Shift. How near a colour counts, 0 to 100. |
| D | Gradient | Straight or round, between two colours or along the palette, with dither: none, 2×2, 4×4 or 8×8. |
| L R O | Line, rectangle, ellipse | Shift: 45 degree steps, square, circle. Filled or outline. |
| M, Q, W | Select by area, lasso, colour | Shift adds, Alt takes away. |
| V | Move | Moves the selection, or the layer. |
| C | Crop | Changes the canvas. |
| I | Pick a colour | Also: hold Alt with any drawing tool. |

There is no blur tool in pixel art. The mockup's drop is the brush's **Soften** setting.

**Mirror** repeats every stroke left to right, top to bottom, or both. A dashed line shows the middle and can be dragged, half pixels included.

## Colours

A palette is a `.gpl` file, the plain text format that other pixel programs share. It belongs to one picture or, as `library/palettes/<name>.gpl`, to many. With **Only these colours** on, every tool lands on the nearest colour in the palette, the brush included. Changing a colour in the palette can change it in the picture as well.

## Undo

A step keeps only the rectangle that changed, before and after, packed. Not the picture. All pictures together keep at most 64 MB and 500 steps each; the oldest go first. One stroke is one step. A stroke that changed nothing is none.

## Limits

8192 by 8192 pixels, 64 layers, 1,000 frames, 16,384 on each side for a sheet. Past that, the editor says which limit it is.

## Left out

Indexed PNG files (they open, and are saved in full colour), colour profiles, tiles inside a picture (see `maps.md`), brushes from pictures.
