# Text as a shape, in named styles
<!-- dangle: depends=572,062 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A scene can hold text. The player lays it out itself from font files in the project, so the editor, videos and the web show the same thing. This plan does the format, the styles file, layout and drawing. It carries out "Text is a shape", "Text styles" and "The same everywhere" in `docs/design/text-and-boards.md`.

Files: `crates/strobe-player/Cargo.toml`, `src/format.rs`, new `src/text.rs`, `src/paint.rs`, `src/tween.rs`, `src/art.rs` (`Library`); `crates/strobe-core/src/project.rs`, `check.rs`; the template's `scenes` skill, `fonts/`.

## The format

```json
{"id":"shape-4","kind":"text","x":440,"y":80,"w":400,"h":60,"text":"Press Play\nto begin","style":"Title","fill":"#ef4444"}
{"id":"small","kind":"text","x":440,"y":150,"w":400,"h":30,"text":"v1","style":"Text","letters":{"size":14,"align":"right"},"fit":"shrink","fill":"#1f2430"}
```

| Field | Meaning |
|---|---|
| `text` | Required for this kind, may be empty. `\n` is a new line. |
| `style` | A name from `fonts/styles.yaml`. Left out: `Text`. |
| `letters` | Any of `font size line spacing weight align valign also`, for this shape only. |
| `fit` | Left out: words wrap at `w`. `line`: never wraps. `shrink`: never wraps, and is made smaller until it fits `w` and `h`, never larger. |

These four on another kind, and `points` or `src` on text, are errors. `fill`, `stroke`, `rot`, `skew`, `opacity`, `blend`, `tie`, `pin` and `inside` work. `VERSION` stays 1; old scenes save byte for byte the same. In `to_text` write `text style letters fit` in that order after `h`.

`fonts/styles.yaml`:

```yaml
strobe: 1
styles:
  - {name: Text, font: fonts/Inter.ttf, size: 24}
  - name: Title
    font: fonts/Inter.ttf
    size: 46
    weight: 800
    align: center
    sets: [basic]
    chars: ♥★
```

| Field | Left out |
|---|---|
| `font` (project path), `size` (scene units, over 0) | `font`: that of the style `Text`; `size`: 24 |
| `line` (part of the size) | 1.2 |
| `spacing` (units between letters) | 0 |
| `weight` (1 to 1000) | the font's own; ignored by fonts without a range |
| `align` `left center right`, `valign` `top middle bottom` | `left`, `top` |
| `also` (more fonts, tried in order) | none |
| `sets` (`numbers basic latin greek cyrillic`), `chars` | none; only exports use them (250) |

## text.rs

Add `parley = { version = "0.14", default-features = false, features = ["std"] }` and `skrifa = "0.50"` (both Apache-2.0 or MIT, and tried in WebAssembly). Put them behind a Cargo feature `text`, on by default. Without it a text shape draws nothing and everything else compiles.

```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Letters { /* the eight fields above, each an Option; also: Vec<String> */ }
#[derive(Clone, Debug, PartialEq)]
pub struct Style { pub name: String, pub letters: Letters, pub sets: Vec<Set>, pub chars: String }
pub struct Styles { pub list: Vec<Style> }                 // parse, check, to_text (one style per line)
/// The project's fonts and what was laid out before.
pub struct Fonts { /* parley's two contexts, the registered files, the cache */ }
impl Fonts {
    /// False when the bytes are no font.
    pub fn add(&mut self, path: &str, bytes: Arc<[u8]>) -> bool;
    pub fn lay(&mut self, words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> Arc<Laid>;
}
pub struct Laid { pub path: Path /* lyon, from the box's corner */, pub bounds: [f32; 4], pub size: f32, pub lines: Vec<Line>, pub missing: Vec<char> }
/// style, then the shape's letters on top, then the defaults.
pub fn look(styles: &Styles, shape: &Shape) -> Letters;
```

`Library` gets `styles: Styles` and `fonts: Mutex<Fonts>`, so `Painter::scene(…, &Library)` keeps its signature. Clones of a library share the fonts (`Arc`).

**How to lay out.** Traps found while trying this:

- Make the `Collection` with `system_fonts: false` and register each file with `FontInfoOverride { family_name: Some(path) }`. Styles then ask for a font by its path, and two files of one family never mix.
- The font stack is `font`, then `also`, then nothing. Never a generic family.
- `set_alignment` goes before `break_all_lines`.
- `overflow_wrap` is `Anywhere`, so one long word breaks and does not leave the box.
- A run's `normalized_coords()` go to skrifa through `NormalizedCoord::from_bits(c.to_bits())`. Forgetting this draws every weight as regular.
- Glyph 0 means the font lacks the character: list it in `missing` and draw an empty upright box, 0.5 by 0.7 of the size, line 0.05.
- No hinting and no rounding, so slow moves stay smooth. Outlines come from skrifa's pen into a lyon path, y turned round.
- The box places the block, it never cuts it off: text that is too tall sticks out, downwards for `top`, both ways for `middle`.
- `line`: the box's `w` only says where the text is anchored: left, middle or right, by `align`.
- `shrink`: lay out at the full size, scale by the smaller of `w / width` and `h / height`, and lay out once more with the new size.
- An unknown style or a font that is not there: use the style `Text`; without that, nothing is drawn. Never panic.

**Cache.** Key: words, look, fit, size, as a hash with the full key compared. Keep 2,000, drop the oldest half when full. A text on 5,000 frames is laid out once.

**Drawing.** In `Painter`, `Kind::Text` gives `Laid.path` wherever `path()` is used today: fill with the **non-zero** rule (fonts have overlapping outlines), stroke, and clip for `inside`. Put the mesh in the painter's cache under the same key.

**Tween.** The same id with the same words mixes place, size, turn, colour and `letters.size` and `letters.spacing`. Everything else, the words too, comes from the first key. Text never morphs into another kind; a left-over one fades, as an instance does.

## Reading files

`strobe-player` knows no YAML: its `Styles` is made from a `serde_json::Value`, which `strobe-core` reads with `yaml.rs` (062; `docs/design/settings.md`, "YAML files that are part of the work"). `project::library` reads `fonts/styles.yaml` and every font that a used style, its `also`, or a shape's `letters` names, with the reader for bytes that 040 made for pictures (limit 40 MB). Clips' texts count too. The editor keeps their stamps as it does for art, so changing a style outside changes the stage. A broken styles file is a problem in the list, not a stop.

A new project gets `fonts/Inter.ttf`, `fonts/Inter-OFL.txt` and `fonts/styles.yaml` with the style `Text`. Template files are text today; add `pub const FONT: (&str, &[u8])` with `include_bytes!` and write it in `create` when nothing is there. Fetch it once into `crates/strobe-core/template/fonts/`:

- `https://raw.githubusercontent.com/google/fonts/main/ofl/inter/Inter%5Bopsz,wght%5D.ttf`, 876,576 bytes, sha256 `29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031`
- `https://raw.githubusercontent.com/google/fonts/main/ofl/inter/OFL.txt`

A project made before this, without a styles file, falls back to that same built-in font in the editor, and the first new text (230) writes both files.

`strobe check`: a style that does not exist ("scenes/a.scene.json: shape-4 uses the style Headline, which fonts/styles.yaml does not have"), a font file that does not exist, two styles with one name, and characters missing from the fonts, one line per scene and style.

## Tests

- Round trip of both examples and of a styles file. Errors for `"text"` on a rectangle, `"size":0`, `"align":"justify"`, `"font"` on a style that is not in the project folder.
- Wrap: "one two three" in a narrow box gives 3 lines, in a wide one 1; `line` always 1; `shrink` in half the width gives half the size within 1 %.
- Centre: the middle of `bounds` is the middle of the box within 0.5 units, for `line` too.
- `also`: a character only the second font has is drawn and not in `missing`; one that neither has is in `missing`. Make a tiny second font by fetching nothing: use Inter for both and a character outside it, such as `漢`.
- `weight` 400 and 800 give different widths. The same call twice gives the same `Arc`.
- The Play tab shows text that stands in a scene and in a clip (551).
- In `strobe-gpu/tests/picture.rs`: a big "O" has the background in its middle; a picture inside "I" is seen only in the letter.
- Release build: 1,000 different short texts in under 1 second; print the time.
- `cargo build -p strobe-player --no-default-features` and `--target wasm32-unknown-unknown` (only when that target is installed).
- Render a scene with a title, a wrapped paragraph, an outlined and a turned text, and look at it.

## The guide for agents

In the `scenes` skill, a part "Text" with the examples, the table and the styles file. Remove "there are no text shapes". Advice: change the style, not each shape; a new look used twice is a new style.

If `crates/strobe-core/src/summary.rs` is there (067): a text shape is shown as `words, style Title, "Press Play…"` with at most 40 letters, and `summary::difference` tells changed words and styles.

## Left out

`{ }` in text (210), growing clips (220), the tool and editing (230), choosing fonts (240, 245), smaller fonts in exports (250), several looks in one text, vertical text, coloured emoji.

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
