# A picture made of pixels, with undo

<!-- dangle: depends=950 -->

Carries out "Pixels stay pixels", "Undo" and "Limits" of `docs/design/pixel-art.md`. No window in this plan: the engine and its tests only.

**Goal:** `strobe-core` can open a PNG, draw on it with a pencil and an eraser, undo, and save it without losing an outside edit.

Read first: `AGENTS.md`, `docs/design/pixel-art.md`, `crates/strobe-core/src/project.rs` (stamps and safe writing), `crates/strobe-core/src/editor.rs` (how commands, one step per drag and conflicts work there; do the same here).

## Files

| File | What |
|---|---|
| `crates/strobe-core/Cargo.toml` | `png = "0.18"` (MIT or Apache-2.0; `strobe-player` uses it since plan 040) and `lz4_flex = "1"` (MIT). |
| `crates/strobe-core/src/project.rs` | `write_bytes` |
| `crates/strobe-core/src/pixels/mod.rs` | `PixelEditor`, `PixelCommand` |
| `crates/strobe-core/src/pixels/bitmap.rs` | `Bitmap`, `Rect`, reading and writing PNG |
| `crates/strobe-core/src/pixels/history.rs` | `History` |
| `crates/strobe-core/src/pixels/draw.rs` | whole-pixel lines and tips |
| `crates/strobe-core/tests/pixels.rs` | tests |

## Reading and writing bytes

Plan 040 added `Project::bytes(path)`, which gives the bytes and the stamp. Add its partner beside `write`:

```rust
pub fn write_bytes(&self, path: &str, new: &[u8], stamp: Option<&str>) -> Result<String, String>;
```

`write_bytes` has the same promise as `write`: a temporary file, sync, rename, the old file's permissions, and `Err(CHANGED)` when the stamp is no longer the file's. Move the shared part of `write` into one private function that both call. `write` keeps its own check that text never replaces a picture or a sound; `write_bytes` replaces only files that `kind()` does not call `doc`, `scene`, `text` or `code`.

## The picture

`strobe_player::Picture` (plan 040) is a finished picture for the graphics card: colors multiplied by their see-through part, with smaller copies. It cannot be drawn on. The one to draw on is new and is called `Bitmap`; its pixels are as they are in the file.

```rust
#[derive(Clone, PartialEq)]
pub struct Bitmap { pub w: u32, pub h: u32, data: Vec<[u8; 4]> }   // rows from the top, red green blue see-through
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }   // empty when w or h is 0 or less

impl Bitmap {
    pub fn new(w: u32, h: u32) -> Self;                 // all see-through
    pub fn parse(png: &[u8]) -> Result<Bitmap, String>; // any PNG: grey, palette, 16 bit; becomes 8 bit RGBA
    pub fn to_png(&self) -> Vec<u8>;                     // always 8 bit RGBA
    pub fn get(&self, x: i32, y: i32) -> [u8; 4];        // outside: [0; 4]
    pub fn set(&mut self, x: i32, y: i32, c: [u8; 4]);   // outside: nothing
    pub fn copy(&self, r: Rect) -> Bitmap;
    pub fn paste(&mut self, from: &Bitmap, x: i32, y: i32); // replaces, no mixing
    pub fn bytes(&self) -> &[u8];
}
```

- `set` stores `[0; 4]` for any color whose last byte is 0. `parse` does the same.
- Use the `png` crate's `Transformations::EXPAND | STRIP_16` and turn grey and RGB into RGBA yourself.
- Limits: 1 to 8192 on each side. The message: "This picture is 9000 by 400. Strobe opens pictures up to 8192 by 8192."

## Undo that stays small

```rust
pub struct History { undo: Vec<Step>, redo: Vec<Step>, bytes: usize }
struct Step { at: Rect, before: Packed, after: Packed }        // lz4 of the pixels in the rectangle
```

- While a stroke is going on, the editor keeps a copy of the picture as it was (one, reused) and the rectangle touched so far. When it ends, the step is cut down to the pixels that differ. Nothing differs: no step.
- At most 500 steps and 64 MB of packed data in one `History`. When a new step goes over, the oldest are dropped. `pub const KEEP_BYTES: usize` and `KEEP_STEPS`.
- Undo pastes `before` back, redo `after`. Both answer with the rectangle that changed.
- Later plans add steps for other things (canvas size, layers, frames). Make `Step` an enum with one variant, `Pixels`, now.

## Commands

```rust
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum PixelCommand {
    State {},
    Tool { tool: PixelTool },                 // "pencil" | "eraser" | "pick"
    Color { color: String },                  // "#rrggbb" or "#rrggbbaa"
    Size { size: u32 },                       // 1 to 64
    CleanLines { on: bool },
    /// In pixels of the picture, with fractions; the pixel is the whole part. Pressure 0 to 1.
    Pointer { phase: Phase, x: f32, y: f32, #[serde(default = "full")] pressure: f32, #[serde(default)] shift: bool, #[serde(default)] alt: bool },
    Undo {}, Redo {}, Save {}, Reload {}, Overwrite {},
}
```

`Phase` is the one in `editor.rs`. The JSON names are the ones the window and agents will send: `{"do":"pointer","phase":"down","x":3.4,"y":7.9}`.

```rust
impl PixelEditor {
    pub fn open(project: Project, path: &str) -> Result<Self, String>;
    pub fn run(&mut self, c: PixelCommand) -> Result<(), String>;
    pub fn state(&self) -> serde_json::Value;
    pub fn refresh(&mut self) -> Result<bool, String>;      // same meaning as Editor::refresh
    pub fn picture(&self) -> &Bitmap;                      // what to show, a stroke in progress included
    pub fn take_changed(&mut self) -> Option<Rect>;         // for the graphics card: what changed since last asked
    pub fn dirty(&self) -> bool;
}
```

`state()`: `{ "path", "w", "h", "tool", "color", "size", "cleanLines", "canUndo", "canRedo", "dirty", "conflict", "dragging" }`.

## Drawing

- Between two pointer events the pencil draws a line, so a fast hand leaves no gaps. Whole numbers only (Bresenham). The first point of the line was drawn by the event before.
- A tip of size n is an n by n square, except from 3 up a round one: the pixels whose middle is within n/2 of the tip's middle. Even sizes have their middle on the corner of a pixel.
- The pencil replaces pixels when its color is solid. With a see-through color it lays the color over what was there **at the start of the stroke**, so crossing your own stroke does not get darker.
- The eraser sets `[0; 4]`.
- **Shift** at the start of a stroke draws a straight line from where the last stroke ended.
- **Clean lines** (on to begin with, size 1 only): when the last three pixels of the stroke form an L, the corner goes back to what it was. This makes a hand-drawn diagonal one pixel wide.
- `pick`, or `alt` with any tool, takes the color under the pointer and changes nothing. See-through pixels are not picked.

## Outside edits

As in `Editor`: `refresh` reads the file again when its stamp changed and there is nothing unsaved. With unsaved changes it sets `conflict`. `Reload` takes the file's picture as one undo step (the whole picture is the rectangle; when the size differs, history is cleared). `Overwrite` writes ours.

## Tests

In `crates/strobe-core/tests/pixels.rs`. Make a temporary project the way `tests/editing.rs` does.

1. A 3 by 2 picture goes through `to_png` and `parse` and is the same. A see-through pixel with a color in it comes back as `[0, 0, 0, 0]`.
2. `parse` reads a grey, a palette and a 16 bit PNG. Make them in the test with the `png` encoder.
3. Down at (1, 1), move to (9, 4), up: every column from 1 to 9 has a pixel. Undo gives the first picture back, redo the second.
4. A stroke outside the picture, and one that paints a color over the same color, add no undo step.
5. 2,000 strokes on a 2048 by 2048 picture: `History` stays at or under 500 steps and 64 MB, and 500 undos work.
6. Clean lines: down (0,0), move (1,0), (1,1), (2,1), (2,2) leaves exactly the diagonal (0,0), (1,1), (2,2).
7. A see-through color crossing itself in one stroke has one strength everywhere.
8. Save, change the file from outside, draw, save again: `conflict` is true and the file is the outside one. `Overwrite` then writes ours.

## Left out

The window, other tools, brush, selection, palettes, layers, frames. `pressure` is accepted and not used yet.

Done when: `cargo test -q -p strobe-core` and `scripts/test.sh`
