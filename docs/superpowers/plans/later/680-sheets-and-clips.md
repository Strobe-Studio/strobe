# Sheets in and out, clips from frames, whole pixels in scenes

<!-- dangle: depends=670 -->

Carries out "Pixels stay pixels" for scenes in `docs/design/pixel-art.md`, and joins frames to the library.

**Goal:** a sheet of frames from anywhere becomes frames in Strobe, frames become a clip that a scene can use, and pixel art in a scene moves in whole pixels.

Read first: `crates/strobe-core/src/pixels/`, `crates/strobe-player/src/format.rs` (the shape kinds `pixels` and `clip`; made by the plans for clips and pixel layers), `.agents/skills/scene-format/SKILL.md`, `src/library.tsx` or whatever file draws the Library.

## 1. A part of a picture in a shape

If `Shape` of kind `pixels` has no way yet to show a part of its picture, add one field:

```json
{ "id": "shape-1", "kind": "pixels", "src": "library/ball.png", "x": 0, "y": 0, "w": 64, "h": 64, "cell": [16, 0, 16, 16] }
```

`cell` is left, top, width and height in pixels of the picture; left out means all of it. Checked: whole numbers, not negative, width and height at least 1. A cell that lies outside the picture draws nothing and is a finding in `strobe check`. In a tween, the cell of the first key holds. In `paint.rs` it only changes the texture coordinates. Neighbouring cells must not bleed in: keep the coordinates half a pixel inside when the picture is smoothed.

## 2. Whole pixels

Also on that shape: `"whole": true`, left out when false. `Painter` then rounds the shape's **drawn** place so that its corner falls on a multiple of its own pixel size (`w / cell width`) counted from the scene's corner, and samples the nearest pixel, as `"crisp": true` (plan 040) does. `crisp` alone only keeps hard edges; `whole` is about where it stands, and includes `crisp`. The stored numbers, the tween and what code reads stay exact. When the shape is turned by anything but quarters, only the sampling changes.

Under Properties of a pixel layer: the switch **Whole pixels**. It is on by itself for pictures up to 256 pixels wide. When the shape's size is not a whole multiple of the picture's, one dim line says "Pixels are 3.4 units wide, so some look larger than others." with the button **Fix**, which rounds the size.

## 3. A clip from frames

Library, on a picture with frames: **Make a clip**. Also `strobe clip library/ball.png` and `strobe_core::pixels::clip_from(project, path, tag) -> Result<String, String>`, which answers with the new path.

- One layer, one key for each frame, one `pixels` shape with the same id in each, `cell` and, for pixel art (up to 256 wide), `whole` set, no tween.
- Clip size: the picture's. Speed: the picture's `fps`. A frame with `hold` 3 is held for 3 frames.
- Tags become frame labels at their first frame.
- The name is the picture's with a capital letter: `library/Ball.clip.json`; never over an existing file.
- `ball.pixels.json` gets `"clip": "library/Ball.clip.json"`. When frames are added, removed, moved or held longer later, saving the picture writes the clip's keys again, **as long as** the clip is still only what Strobe made: compare it with what would have been made before the change. If somebody has changed the clip by hand, leave it and say so once: "Ball was changed by hand, so its frames were not updated." with the button **Update anyway**.

## 4. Sheets from outside

File, Import, or dropping a PNG or GIF on Files, or on an open picture as new frames. A page of its own shows the sheet with a grid over it and asks:

- **Cell size**, guessed: the first of 16, 24, 32, 48, 64, 128, and the picture's height, that divides both sides and for which the lines of the grid cross the fewest pixels that are not see-through.
- **Space between** and **edge**, 0 to begin with.
- **Skip empty cells**, on. **Speed**.

The preview at the right plays it while you change the numbers. **Import** writes the picture, its `.pixels.json` and one layer.

GIF: use the `gif` crate (0.14, MIT or Apache-2.0) with full frames put together as the format says. Its times, in hundredths of a second, become `hold` at the fps that fits best among 12, 24, 25, 30, 50, 60.

A side file from other pixel programs with the same name and `.json`, with `frames` that hold `frame: {x, y, w, h}` and `duration` (the common export), is used for places and times instead of the grid. Both forms occur: `frames` as a list and as an object.

## 5. Out again

Menu File, Export frames: the sheet as it is, a GIF (gaps allowed only as fully see-through pixels; more than 255 colors are reduced with the `reduce` of plan 650), or numbered PNG files. A scale of 1 to 16, whole numbers. Also `strobe frames library/ball.png out.gif --scale 4`.

## Tests

1. `cell` and `whole` go through JSON; an old file is the same byte for byte after saving.
2. A scene with a 16 pixel picture at 4 units per pixel, x tweened from 0 to 10 with `whole`: rendered frames show it only at multiples of 4.
3. Two cells side by side, one red and one blue, drawn at 3.3 times: no blue in the red one.
4. `clip_from` on four frames with holds 2, 1, 2, 1 gives keys at 1, 3, 4, 6 and a length of 6.
5. Adding a frame updates the clip; after moving one shape in the clip by hand it does not.
6. The guess finds 32 in a sheet of 8 by 4 cells of 32, with drawings that do not touch the edges.
7. A GIF exported and imported again is the same picture for each frame.
8. In the window: make a clip from `ball.png`, put it on the stage, play it. Look at the screenshots.

Update the format's description in the template's scenes skill with `cell` and `whole`.

## Left out

Packing several pictures into one sheet for publishing, animated PNG and WebP, sheets with frames of different sizes other than by the side file.

Done when: `scripts/test.sh`
