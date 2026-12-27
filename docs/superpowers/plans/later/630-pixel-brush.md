# A brush that feels the pen

<!-- dangle: depends=620 -->

Carries out row B of the table in `docs/design/pixel-art.md`.

**Goal:** a round brush with a soft or hard edge, where pressure sets the size, the strength or both. It is the first tool that is for painting, not for pixel art, and it must feel smooth on a picture of 4096 by 4096.

Read first: `crates/strobe-core/src/pixels/` (strokes, tips and undo), `src/pixels.tsx`. `nsh` reports `pressure` from 0 to 1 in `TouchPoint` and in `CoalescedSample`; without a pen it is 0.5 while a button is down.

## Files

New `crates/strobe-core/src/pixels/brush.rs`; `pixels/mod.rs`; `crates/strobe-core/tests/pixels.rs`; `src/pixels.tsx`; `src/pixels.ts`; `src/icons.tsx`.

## Commands

`PixelTool` gains `brush` and `soften` is a setting of it:

```json
{ "do": "brush", "size": 24, "hard": 80, "strength": 100, "smooth": 30, "pressure": "size", "soften": false }
```

| Field | Range | Meaning |
|---|---|---|
| `size` | 1 to 512 | the tip's width in pixels |
| `hard` | 0 to 100 | how much of the radius is solid before it fades |
| `strength` | 1 to 100 | how strong one stroke is at most |
| `smooth` | 0 to 100 | how much a shaky line is calmed |
| `pressure` | `none`, `size`, `strength`, `both` | what pressing harder changes |
| `soften` | yes or no | mixes the pixels under the tip instead of adding color |

Every field may be left out and then stays. `state()` has them under `"brush"`.

## How a stroke is made

1. **Cover.** The stroke keeps one byte for each pixel of the picture it has touched: how much paint is there, 0 to 255. Keep it in tiles of 64 by 64 made when needed, not one array for the whole picture.
2. **Dabs.** Along the path, put a tip every `max(0.5, 0.12 * width)` pixels, places between pixels included. The width and strength between two events change evenly from one to the other.
3. **One tip:** the cover at distance d from the middle is 1 up to `hard% * r`, then falls to 0 at r with `1 - t * t * (3 - 2 * t)`. The outermost pixel is softened by how much of it is inside, also at `hard` 100. Tips under 2 pixels wide spread their cover over the four nearest pixels, so thin lines do not flicker.
4. **Joining:** a tile keeps the **larger** of what is there and the new tip, not the sum. A stroke therefore never gets darker where it crosses itself or where dabs overlap.
5. **Laying it on:** the picture shown is always worked out from the picture at the start of the stroke, the cover, the strength and the color: normal mixing with see-through taken into account. Only the rectangle that changed since the last event is worked out again.

Mixing colors: for source color S with cover a over D with see-through part b, `o = a + b * (1 - a)` and each color is `(S * a + D * b * (1 - a)) / o`. Whole numbers with rounding, not floats, so the same stroke gives the same bytes on every computer.

**Pressure:** size goes from 15% to 100%, strength from 0% to 100%, both along `p^0.7`. A device without pressure (all samples are 0.5) counts as 1. The engine decides this for a whole stroke from its first sample: exactly 0.5 and pointer type mouse. Add `"pen": true` to the pointer command, and send it when the pointer type is `pen`.

**Smooth:** the point drawn follows the pointer: `p += (pointer - p) * (1 - smooth% * 0.9)` for each sample. When the pen is lifted the line goes to where it was lifted.

**Soften:** the same cover; each pixel moves towards the average of the 3 by 3 around it, by the cover. Take the averages from the picture at the start of the event, multiplied by the see-through part, or edges get dark fringes.

**Eraser:** when the brush was used last, the eraser takes the brush's tip and lowers the see-through part by the cover. When the pencil was used last, it stays the square eraser. A switch in Properties shows which: **Hard** or **Soft**.

The brush works with mirror drawing: each dab is repeated, joined into the same cover.

## In the window

- Brush (B) comes after Pencil. The icon is the mockup's.
- Properties, section **Brush**: `px`, **Hard** %, **Strength** %, **Smooth** %, **Pressure** with None, Size, Strength, Both, and the switch **Soften**. `[` and `]` change the size by a tenth, at least 1; with Shift they change **Hard** by 10.
- The tip shows as a circle around the pointer at its full size, thin, black under white. Under 6 screen points it is a small cross.
- With a pen, pressure changes the circle too, a second one inside the first.

## Speed

Measure in a release build with `cargo test --release -p strobe-core brush_speed -- --ignored --nocapture`: a stroke of 300 events across a 4096 by 4096 picture with size 200. Each event under 4 ms on average, under 12 ms at worst. Write the numbers you got into the test's comment. When it is slower: work on rows, not on single pixels, and skip rows where the cover did not change.

## Tests

1. A stroke that goes over the same place five times equals one that goes over it once, within 1 step of 255.
2. `hard` 100, `strength` 100, size 9: the middle is the solid color and the outside untouched.
3. Laying a half see-through red over nothing gives red at half, not a darker red.
4. The same samples given one event at a time and all as coalesced ones give the same picture.
5. Pressure 0.2 with `size` gives a thinner line than 1.0; 0.5 from a mouse gives full width.
6. Soften on one color changes nothing; on an edge between red and nothing it brings in no black.
7. One stroke is one undo step, and its packed size is under a tenth of the changed rectangle for a soft line.
8. In the window: draw with B, look at a screenshot at 100% and 800%.

Say in your report whether you tried a real pen tablet. If there was none, say so plainly.

## Left out

Brush tips from pictures, tilt, wet paint, brush presets.

Done when: `scripts/test.sh`
