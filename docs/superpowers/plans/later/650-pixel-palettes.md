# Palettes

<!-- dangle: depends=640 -->

Carries out "Colors" of `docs/design/pixel-art.md`.

**Goal:** a row of colors at the top right, kept in a file, that a picture can be held to.

Read first: `crates/strobe-core/src/pixels/`, `src/pixels.tsx`, `src/ui.tsx` (the color picker), `crates/strobe-core/src/project.rs` (`kind`), `crates/strobe-core/src/check.rs` (`misplaced`), `crates/strobe-core/template/.agents/skills/drawing/SKILL.md`.

## The file

GIMP's palette format, plain text, which most pixel programs read:

```
GIMP Palette
Name: Ball
Columns: 8
#
 58  12  12	outline
127  29  29	shade
239  68  68	red
```

- Reader: skips empty lines and lines starting with `#`; a color line is three numbers 0 to 255, then an optional name. A line that is neither is an error that names the line number.
- Writer: numbers three wide, a tab, the name; what it reads and writes again is the same text.
- At most 256 colors. The palette has no see-through colors; the see-through one is always there and is not in the list.
- `kind()` calls `.gpl` `palette`. `misplaced` accepts it in `library/`. Files shows it with the color icon.

## Which palette a picture has

In this order: the `palette` named in `<name>.pixels.json` (comes with plan 660; leave a function `named_palette(path) -> Option<String>` that answers None for now), `library/<name>.gpl` beside it, `library/palettes/default.gpl`, or none. With none, the row shows the colors found in the picture, most used first, at most 32, under the title **Colors in the picture**, with the button **Make a palette**, which writes them to `<name>.gpl` beside the picture.

## Engine

New `crates/strobe-core/src/pixels/palette.rs`:

```rust
pub struct Palette { pub name: String, pub columns: u32, pub colors: Vec<Swatch> }
pub struct Swatch { pub color: [u8; 3], pub name: String }
impl Palette {
    pub fn parse(text: &str) -> Result<Palette, String>;
    pub fn to_text(&self) -> String;
    pub fn nearest(&self, c: [u8; 4]) -> [u8; 4];      // keeps nothing see-through: under 128 becomes empty, else solid
}
pub fn colors_in(p: &Bitmap) -> Vec<([u8; 4], u32)>;   // most used first
```

`nearest` measures in OKLab (write the short conversion yourself; it is a published formula) and remembers answers in a table of 32 by 32 by 32, so a brush stroke stays fast.

Commands:

```json
{ "do": "palette_open", "path": "library/palettes/warm.gpl" }
{ "do": "palette_set", "index": 2, "color": "#ff5555", "name": "red", "in_picture": true }
{ "do": "palette_add", "color": "#22c55e" }
{ "do": "palette_remove", "index": 5 }
{ "do": "palette_move", "from": 5, "to": 0 }
{ "do": "only_palette", "on": true }
{ "do": "reduce", "count": 16, "dither": 0 }
```

- `in_picture` also changes every pixel of exactly the old color. Palette and pixels are one undo step: `Step::Palette` holds both palettes, next to a pixel step. Group steps with `Step::Several(Vec<Step>)`.
- `only_palette`: every pixel a tool sets goes through `nearest`. The brush then has hard edges. Turning it on changes no pixel that is there; the button **Bring the picture to the palette** does that.
- `reduce` makes a palette of `count` colors from the picture (median cut on the colors and how often they occur, then three rounds of moving each color to the average of its pixels; written by us, about 80 lines) and maps the picture to it, with the Bayer dither of plan 620 when asked. Do not use the `imagequant` crate; its licence is GPL.
- The palette file is saved with the picture, with a stamp of its own and the same care for outside edits. When it changed outside and ours did not, take it.

## In the window

- Section **Palette** at the very top of Properties, above the tool's settings, as in the mockup: squares with 4 points between them, as many in a row as `Columns` says, at most 8. Colors are numbered from 1.
- A press takes the color; a right press takes it as the second color. The one in hand has a light ring. Resting on one shows its name and code.
- A double press opens the color picker for that swatch, with a name field and the switch **Change it in the picture too**, on to begin with.
- Dragging reorders. The last square is `+` and adds the color in hand. Delete removes the swatch that has the focus.
- The section's menu: Open another palette, Save as, **Only these colors**, Bring the picture to the palette, Fewer colors (asks how many).
- Keys 1 to 9 take the first nine colors.
- Opening a `.gpl` from Files shows the same squares, larger, in a page of its own. Reuse the component.

## For agents

Add to the template's drawing skill: palettes are `.gpl` in `library/`, what the format looks like, and "when a picture has a palette, use only its colors".

## Tests

1. A palette goes through `parse` and `to_text` and is the same text. A broken line 7 is named in the error.
2. `nearest` gives a palette color back for itself, for all 256 of a test palette.
3. With `only_palette`, a soft brush stroke leaves only palette colors and empty pixels.
4. `palette_set` with `in_picture`, then undo: both are as before.
5. `reduce` to 4 on a picture that has exactly 4 colors gives exactly those.
6. In the window: open the example's `ball.png`, make a palette, change red, see the picture change; look at a screenshot next to the mockup.

## Left out

Color cycling, palettes for scenes and vector shapes, importing `.ase` palettes.

Done when: `scripts/test.sh`
