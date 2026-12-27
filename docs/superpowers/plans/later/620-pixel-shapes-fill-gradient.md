# Fill, line, rectangle, ellipse, gradient and mirror

<!-- dangle: depends=610 -->

Carries out rows G, D and L R O of the table in `docs/design/pixel-art.md`, and "Mirror".

**Goal:** the remaining drawing tools for pixel art, all landing on whole pixels, all working mirrored.

Read first: `crates/strobe-core/src/pixels/`, `src/pixels.ts`, `src/pixels.tsx`.

## Files

`crates/strobe-core/src/pixels/draw.rs` (lines, ellipses), new `pixels/fill.rs` (fill, gradient), `pixels/mod.rs` (commands), `crates/strobe-core/tests/pixels.rs`, `src/pixels.tsx`, `src/pixels.ts`, `src/icons.tsx`.

## Commands

`PixelTool` gains `fill`, `gradient`, `line`, `rect`, `ellipse`. New commands:

```json
{ "do": "second_color", "color": "#7f1d1d" }
{ "do": "swap_colors" }
{ "do": "shape_style", "filled": true }
{ "do": "fill_style", "near": 0 }
{ "do": "gradient_style", "round": false, "dither": 4 }
{ "do": "mirror", "x": 8.0, "y": null }
```

- `near`: 0 to 100. `dither`: 0, 2, 4 or 8. `mirror`: where the middle is, in pixels, a whole or a half number; `null` is off. Every value is in `state()` under the same name.

## Tools

Shapes are drawn **again from the picture as it was** on every pointer move, so the preview is the result. One drag is one step. A click without a drag draws one pixel for a line and nothing for the others.

- **Line:** Bresenham with the pencil's tip. Shift: the nearest of the 16 directions that give even steps (0, 1 in 2, 1 in 1, 2 in 1, and so on round).
- **Rectangle:** corners are the two pixels, both included. The outline is as thick as the tip and grows inwards. Shift: square. Alt: from the middle.
- **Ellipse:** fits the same box exactly, for even and odd sizes, symmetric in both directions. Use the midpoint method that takes the box, not a middle and a radius: with a radius, even sizes come out lopsided. Box sizes 1 and 2 are a full rectangle.
- Alt means "from the middle" only for these three; picking with Alt is for the other tools.
- **Fill:** starts at the pixel pressed and spreads to the four neighbours whose color is within `near`. The distance is the largest difference among the four numbers, times 100 / 255. Two fully see-through pixels are the same. Shift fills every such pixel in the picture. No recursion: a list of row spans. 2048 by 2048 must take under 50 ms in a release build.
- **Gradient:** the drag gives the line from the first color to the second. Round: the first point is the middle, the second the edge. It covers the picture, later the selection. Before the start and after the end the end colors go on.
  - Without dither the colors are mixed (each of the four numbers by itself, see-through included).
  - With dither only the two colors appear: a pixel is the second color when its place along the line is above the threshold of the Bayer matrix of that size at `(x mod n, y mod n)`. Thresholds are `(m + 0.5) / n²`. The matrix is made by a function, not typed in.
- **Mirror** works on every tool, the pencil included: each pixel that is set at x is also set at `2 * middle - 1 - x`; the same for y; both give four. For fill, the start points are mirrored, not the pixels. The gradient is not mirrored.

## In the window

- Tools in the order of the mockup: Pencil, Eraser, Fill, Line, Rectangle, Ellipse, Gradient, Pick. Letters: N E G L R O D I. Icons in the style of the mockup's (`docs/design/ui-mockup.html` holds the SVG of each; draw your own in `src/icons.tsx` in the same manner).
- At the bottom of the tools: two colors, the first in front. A press opens the picker for it, `X` swaps them.
- Properties shows the settings of the tool in hand under its name: Fill: **How near**; Rectangle and Ellipse: **Filled** or **Outline**; Gradient: **Straight** or **Round**, and **Dots** with None, Coarse (2), Medium (4), Fine (8).
- A section **Mirror** with two switches, **Left and right** and **Top and bottom**. The middle starts at the middle of the picture. A dashed line shows it on the picture and can be dragged while the pointer is within 4 points of its end outside the picture; it snaps to half pixels.

## Tests

1. Ellipses for every box from 1 by 1 to 24 by 24: symmetric in both directions, touching all four sides, no gap in the outline (each pixel has a neighbour in 8 directions on both sides).
2. Fill stops at a one-pixel diagonal wall (four neighbours, not eight).
3. Fill with `near` 10 takes a color 20 steps away of 255 and not one 30 steps away.
4. Dither 4 across 64 pixels: only two colors, the share of the second in each block of 8 columns never falls.
5. Mirror left and right on an odd width: the middle column is drawn once and the picture equals its own mirror image. Do the same for an even width.
6. A line from (0,0) to (9,3) with Shift ends where every step has the same length.
7. Each tool: one drag, one undo, and the picture is as before.
8. In the window: choose Rectangle with R, drag, undo. Look at a screenshot with a mirrored drawing and the dashed line.

## Left out

Stars and other shapes, gradients of more than two colors, fills with a pattern.

Done when: `scripts/test.sh`
