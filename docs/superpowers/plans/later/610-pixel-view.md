# Open a PNG and draw on it

<!-- dangle: depends=600 -->

Carries out "What opens" and the first tools of `docs/design/pixel-art.md`. Picture: `docs/design/ui-mockup.html#pixel`.

**Goal:** a PNG opens in a tab with the pixel tools at the left, sharp square pixels in the middle and the color at the right. Pencil, eraser and picking a color work, with zoom and undo.

Read first: `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/studio.ts`, `src/tabs.ts`, `src/tools.tsx`, `src/pages.tsx` (`PicturePage` shows pictures now), `src/properties.tsx`, `ext/strobe-native/src/lib.rs` and `stage.rs`.

## Files

| File | What |
|---|---|
| `crates/strobe-gpu/src/sheet.rs`, `sheet.wgsl` | draws one picture with square pixels |
| `ext/strobe-native/src/pixels.rs` | the `strobe/pixels` view |
| `ext/strobe-native/src/lib.rs` | four functions on `Studio`, and the registration |
| `src/pixels.ts` | the state of the pixel view |
| `src/pixels.tsx` | the page, its tools and its properties |
| `src/pages.tsx`, `src/tools.tsx`, `src/commands.ts`, `src/icons.tsx` | joining it in |
| `.agents/skills/nsh-window/SKILL.md` | one line, see below |

## The engine's side

Open pictures are kept like open scenes: several at a time, one in front. Add to what `open()` holds a list of `PixelEditor` and which one is current. `Scenes` in `strobe-core` shows how; write `strobe_core::pixels::Bitmaps` with the same three functions (`open`, `close`, `current_mut`).

```rust
pub fn open_pixels(path: String) -> Result<String, String>;   // state as JSON
pub fn close_pixels(path: String) -> Result<(), String>;      // refuses when not saved, as close_scene does
pub fn run_pixels(command: String) -> Result<String, String>; // state, with "error" when something went wrong
pub fn refresh_pixels() -> Option<String>;
```

## Drawing it

`strobe_gpu::Sheet` holds one texture. `Sheet::draw(device, queue, encoder, target, size, &Look)` where

```rust
pub struct Look { pub origin: [f32; 2], pub scale: f32, pub back: [f32; 3], pub grid: bool, pub marks: Vec<Mark> }
```

- Nearest sampling, never blurred, in the sRGB handling the rest of the window uses (compare with `Board`: colors must look the same as on the stage).
- Behind see-through pixels: squares of 8 by 8 **screen** points in `#26262a` and `#303036`, cut to the picture.
- `grid`: a one-pixel line between picture pixels, white at 10%, only from 800% up.
- `marks`: outlines in screen points, for the tip under the pointer and later selections: `Mark { points, closed, dashed }`. Black under white, so they show on any color.
- Upload only the rectangle `take_changed()` gives. A new size makes a new texture.

The view `strobe/pixels` takes the props `revision`, `ratio`, `zoom`, `x`, `y` (the picture's top left corner in the view, in points), `pointer` (the pixel under it, or null). It locks the shared state only while it copies the changed rectangle out.

## The window's side

`src/pixels.ts` is to pictures what the scene part of `studio.ts` is to scenes: signals `pixels` (the state), `pixelRevision`, `zoom`, `offset`; functions `usePixels(path)`, `dropPixels(path)`, `runPixels(command)`, `savePixels()`. Saving happens by itself 800 ms after the last change, never during a stroke, as for scenes. It and `studio.ts` are the only files that call `strobe-native`; write that into the skill's second bullet.

Join it to the tabs: `open`, `close`, `isUnsaved`, `unsaved()`, `saveAll()`, `lookOutside()` and Quit treat an open PNG as they treat a scene. Only names ending in `.png` open this way; other pictures keep `PicturePage`.

**Zoom and moving:** the wheel moves the picture; Ctrl and the wheel, or a pinch, zooms around the pointer. Steps: 25, 50, 100, 200, 300, 400, 600, 800, 1200, 1600, 2400, 3200, 6400%. A picture opens at the largest step that fits with 24 points around it. `Ctrl+0` fits, `Ctrl+=` and `Ctrl+-` step. The middle button drags. The zoom is remembered for each open tab, not on disk. The size shows at the bottom right, as in the mockup: `2400%`; a press on it fits.

**Pointer:** use `onTouchStart`, `onMouseMove` and `onMouseUp` as `src/stage.tsx` does. Send `x` and `y` in picture pixels: `(locationX - offset.x) / zoom`. Send every sample in `coalesced` first, in order, then the point itself; without them fast strokes have corners. A pen's `eraser` end draws with the eraser and switches back afterwards.

**Tools at the left,** in the order of the mockup but only what works: Pencil (N), Eraser (E), Pick a color (I). Below them the current color; pressing it opens the same color picker that Properties uses. Move that picker out of `src/properties.tsx` into `src/ui.tsx` if it is not shared already.

**Properties:** a section **Brush** with `px` (1 to 64) and the switch **Clean lines**; a section **Picture** with its size in pixels. `[` and `]` make the tip smaller and larger.

**Menu:** Undo, Redo and Save act on the picture when it is in front. Make this one question, `front()` with `"scene" | "pixels" | "text" | null`, so later views add themselves in one place. Shortcuts of the scene (K, period, comma, arrows) are off while a picture is in front.

**New picture:** File, New picture asks for a name and a size (16, 32, 64, 128, 256, or two numbers), writes `library/<name>.png` and opens it.

When both sides changed, the `Conflict` bar appears with "picture".

## How it should look

As the mockup without Palette, AI and the timeline: the picture in the middle of a dark page (`bg-sidebar`), nothing around it, the zoom at the bottom right on a small dark plate. No borders.

## Tests

- `cargo test -p strobe-core`: `Bitmaps` keeps the undo steps of a picture that is not in front.
- A window test in `App.test.tsx`: put a 16 by 16 PNG into the project copy (`scripts/test.sh` can write it with `printf` from a small file in `examples/first-bounce/library/ball.png`; add that file, drawn like the mockup's ball). Open it, find the toolbar with Pencil, draw a stroke with the test's pointer functions, see that Undo is possible and that the file on disk changed within 2 seconds.
- Run it by hand with `scripts/hidden.sh nsh test --target linux App.test.tsx`; never open a window on the screen.
- Look at a screenshot at 1500 by 920 and at 1000 by 640: pixels are square and sharp, and nothing is cut off.

## Left out

Every other tool, palettes, layers, frames, painting inside a scene.

Done when: `scripts/test.sh`
