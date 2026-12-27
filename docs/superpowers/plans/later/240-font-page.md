# The font page, and bringing fonts in
<!-- dangle: depends=235 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A font in the project opens as a page that shows what it looks like and which characters it has. It carries out "Fonts" in `docs/design/text-and-boards.md`. Picture: `ui-mockup.html#font`, its middle part.

Files: `crates/strobe-player/src/text.rs`; `ext/strobe-native/src/lib.rs`, new `src/sample.rs`; `crates/strobe-core/src/project.rs`, `Cargo.toml`; `src/studio.ts`, new `src/font.tsx`, `src/panes.tsx`, `docs/design/window.md`, new `Font.test.tsx`.

## The engine

In `text.rs`:

```rust
pub struct FontFacts { pub family: String, pub style: String, pub weights: Option<[f32; 2]>, pub glyphs: u32, pub chars: Vec<(u32, u32)> /* ranges, sorted */ }
pub fn facts(bytes: &[u8]) -> Result<FontFacts, String>;
```

Read with skrifa (`charmap()`, names, axes). Control characters and private ones (`U+E000` to `U+F8FF`) are counted apart: `private: u32`. A file that is no font: "Bounce.otf could not be read as a font."

**The sample is drawn by our engine,** not with nsh's `registerFont`: that one goes by family name, and two files of one family would get mixed up; and people should see what the game will show. New GPU renderer `strobe/font` in `sample.rs`, built like `stage.rs`, with its own `Painter`, `Board` and `Fonts`:

| Prop | Meaning |
|---|---|
| `font` | the path in the project |
| `words` | the sample text |
| `weight` | for fonts with a range |
| `part` | `sample` or `chars` |
| `from`, `columns`, `cell` | for `chars`: the first character's place in the list, how many in a row, size of a cell in points |
| `ink`, `faint` | colours from the theme |
| `revision`, `ratio` | as on the stage |

`sample` draws the words at 72 points (smaller when they are wider than the view, wrapped to 2 lines at most), then at 32, 20 and 13, each with 20 points between them. `chars` draws one character in the middle of each cell at 0.5 of the cell. Only the rows that can be seen are drawn: a Japanese font has 20,000.

`Studio.fontFacts(path)` gives the facts as JSON, with the ranges.

## Bringing a font in

- Drop a font file on the window, or menu File, "Bring in a file" (080 made `Project::bring(from, folder)`): it goes to `fonts/`.
- `.woff2` is unpacked to `.ttf` or `.otf` with `woff2-patched` 0.4 (Apache-2.0, in `strobe-core` only). If that fails the message says "Bounce.woff2 could not be unpacked. A .ttf or .otf of the same font will work." The `.woff2` itself is not copied. `.woff` and `.ttc` are refused in the same manner; a `.ttc` says "This file holds several fonts."
- A `LICENSE`, `OFL.txt` or `README` lying beside the font is **not** taken along; nothing about licences is asked.
- A name that is taken gets `-2`, as `bring` does.

A `.woff2` or `.woff` that is already in the folder opens with the old card and a button "Unpack it for use".

## The page: src/font.tsx

`FontPage({ path })`, chosen in `panes.tsx` for `kindOf(path) === "font"`.

- Background `bg-sidebar`, 40 points at the sides, everything in one column of at most 1,000 points, scrolling.
- First line: the family and style ("Bounce Regular"), 20 points, semibold; at its right in grey "412 characters".
- Under it a field without a frame, the words to try. At first the project's name and "1,250". It is kept per project in `Storage`, one for all fonts.
- The sample. For a font with a range, a slider **Weight** above it at the right, with round steps of 50.
- A thin gap (32 points), then **Characters**: a row of buttons, "All", "Letters", "Numbers", "Signs", and a search field ("a letter or U+2605"). Then the grid: cells of 48 points, rounded corners, `bg-card` on hover, no lines.
- Pressing a cell shows it large (160 points) in a popover with its code (`U+2605`), and two buttons: **Copy** and **Add to the text**, the second only when a text was selected last on the stage.
- Below the grid, in grey: "And 34 characters without a code, for the font's own use."

The right panel shows for a font: `Weights 100 to 900`, the file's size, and **Used by** with the styles that name it, each a press away from its scene once 245 is there. Until then a plain list.

Loading: the page draws at once; while a large font is read (over 100 ms) the sample's place shows its file name in grey. No spinner.

## Tests

- `facts` of `fonts/Inter.ttf`: family Inter, weights 100 to 900, `A` in, `漢` not.
- `facts` on a text file is the error, not a panic. Also on the first half of a font.
- `bring` with a small `.woff2`: make one for the test once, from a font thinned to a few letters, under 5 KB, in `crates/strobe-core/tests/data/`.
- Window (`Font.test.tsx`, on a copy of the example with `fonts/Inter.ttf` copied in from the template): open it, picture; type other words, picture; "Numbers", picture; press a cell; scroll to the end of the grid.
- Scrolling the grid quickly draws only what is seen: count the characters drawn in one frame, under 1,500.

## Left out

Text styles (245), making or changing fonts, comparing two fonts side by side, fonts from the web or from the computer's own list.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Font.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
