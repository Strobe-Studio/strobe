# Frames and onion skin

<!-- dangle: depends=660 -->

Carries out the frame part of "The files" in `docs/design/pixel-art.md`. Picture: the strip at the bottom of `ui-mockup.html#pixel`.

**Goal:** animate frame by frame inside a picture: several frames, drawings that hold, onion skin, play.

Read first: `crates/strobe-core/src/pixels/file.rs` (the file already has `frames` and `keys`), `crates/strobe-core/src/pixels/mod.rs`, `src/timeline.tsx`, `docs/design/window.md` for the shortcuts.

## How frames work

- A picture has frames 1 to n. Each lasts `hold` ticks at the picture's `fps` (12 to begin with).
- A layer has a drawing of its own on its `keys`. On the frames between, the last one shows. This is the Flash timeline, with frames that may have different lengths.
- In memory each layer keeps one `Bitmap` for each key, not for each frame.
- On disk each layer is one PNG with one cell for each frame, `columns` cells in a row, cells without a key empty. The sheet `ball.png` has the finished picture of **every** frame. `columns` is chosen by Strobe when frames are added: the smallest number whose sheet is not taller than wide; it is kept once a scene or clip uses the sheet.
- The step from one frame to two makes the extra files, as a second layer does.

When the sheet is made larger, places of old cells must not move for those who use them. So: with `columns` fixed, new frames are added in new rows at the bottom.

## Commands

```json
{ "do": "frame", "at": 3 }
{ "do": "frame_add", "after": 3, "copy": true }
{ "do": "frame_remove", "at": 3 }
{ "do": "frame_move", "from": 3, "to": 1 }
{ "do": "frame_hold", "at": 3, "hold": 2 }
{ "do": "key_add", "empty": false }
{ "do": "key_remove" }
{ "do": "picture_fps", "fps": 12 }
{ "do": "onion", "before": 1, "after": 1, "on": true }
{ "do": "tag_set", "name": "walk", "from": 1, "to": 4 }
{ "do": "tag_remove", "name": "walk" }
```

- `frame_add` puts a frame in for all layers. With `copy` the current layer gets a key there that starts as a copy; without, an empty key. Other layers hold.
- Drawing on a frame where the layer has no key makes one first, starting from what shows, as in a scene.
- `frame_remove`: when the removed frame has a key and the next frame holds it, the key moves to the next frame, so the drawing is not lost.
- The last frame cannot be removed. Frame 1 always has a key on every layer; it may be empty.
- Each command is one undo step. `Step::Pixels` gets the key it belongs to. Undo goes to the frame where the change was made.
- Limits: 1,000 frames, and a sheet of 16,384 on each side: "That would make the sheet 17000 pixels tall. Use fewer frames, or a second picture."

The onion is not saved in the file; the window remembers it for each project.

## Drawing on the graphics card

`Sheet` (`crates/strobe-gpu/src/sheet.rs`) draws up to 5 more pictures under the current one. Frames before are tinted red (`#ef4444`), frames after blue (`#4c9dff`), 60% of the tint, at 35% strength, each further one at half of that. The onion shows the current layer only, or all with **All layers**. While playing there is no onion and no grid.

Playing counts from the clock, like the stage does (`ext/strobe-native/src/stage.rs`), and sends the frame with an event. Textures of all frames are kept while it plays, at most 256 MB; beyond that, frames are uploaded as they come.

## In the window

The strip at the bottom, as in the mockup:

- Header: **Frame 1 of 4**, then at the right **Onion skin** (a switch; its menu sets 0 to 5 before and after) and the speed, `12 fps`.
- One row per layer. A key is a cell with a dot, a held frame is the same cell going on. A frame with `hold` 2 is twice as wide. A yellow line is the playhead; it can be dragged.
- Tags are thin bars above the rows with their name; dragging their ends changes them. Selecting frames and pressing Enter in the name field makes one.
- The strip reuses the drawing parts of `src/timeline.tsx`. If that file cannot be used for frames of different widths, write `src/frames.tsx` and share only the row header.
- 100 frames and more: only those in view are drawn.

Keys, the same as on the stage: K keyframe, Shift+K empty keyframe, `.` and `,` longer and shorter, Left and Right one frame, Space plays. New: Ctrl+Alt+N adds a frame after this one. While a selection floats, the arrow keys move it and not the frame.

Play in the top row plays the picture when a picture is in front. Playing repeats the tag the playhead is in, else all frames.

## Tests

1. Four frames, a second layer with one key: saved, opened, equal. The layer's PNG has its drawing only in the first cell. The sheet has the shine in all four.
2. `frame_remove` on a key that is held afterwards keeps the drawing.
3. Moving a frame moves the keys of all layers, and undo puts them back.
4. Drawing on a held frame makes a key and leaves the frames before unchanged.
5. A fifth frame with `columns` 4 in use goes into a second row, and the first four cells are unchanged byte for byte.
6. Undo of a stroke on frame 2 while frame 4 shows goes to frame 2.
7. 200 frames of 64 by 64 on 3 layers open in under half a second in a release build.
8. In the window: add three frames, draw on each, turn the onion on, play. Look at screenshots of the onion and of the strip.

## Left out

Tweens between frames, sound in the strip, importing sheets and GIF files (next plan).

Done when: `scripts/test.sh`
