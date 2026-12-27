# Smaller fonts for finished work, and missing characters
<!-- dangle: depends=245 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A finished game carries only the characters it can show, and lays them out exactly as the editor did. This plan makes the smaller fonts and reports what is missing; the publishing step puts them into the game. It carries out "In exports" in `docs/design/text-and-boards.md`.

Files: new crate `crates/strobe-fonts` (`Cargo.toml`, `src/lib.rs`, `src/thin.rs`, `src/needed.rs`, `tests/same.rs`); `crates/strobe-core/src/check.rs`; `crates/strobe-cli/src/tools.rs`, `src/main.rs`; the template's `check-your-work` skill.

## A crate of its own

`strobe-fonts` is AGPL-3.0 like the editor, since only the publisher uses it. It depends on `strobe-player`, `strobe-core`, `read-fonts` 0.47, `write-fonts` 0.56, `skrifa` 0.50 (the versions `parley` 0.14 uses) and `fontcull` 2 (MIT). `strobe-core` does not depend on it; the finding of characters that are missing is in `strobe-core`.

## Which characters: needed.rs

```rust
pub struct Need { pub chars: BTreeSet<char>, pub weights: BTreeSet<u16> }
/// For every font file, what the project can show with it.
pub fn needed(project: &Project) -> Result<BTreeMap<String, Need>, String>
```

For each text in every scene and clip that is used (boards do not count), with its look:

1. **Fixed words:** the pieces that are `Plain`.
2. **A value whose name is a setting of a clip:** its default, and what every instance in the project gives it (`set`), through `tie: set.x` too. All those characters.
3. **Anything that can change while playing:** the scene's own settings, named values, and clip settings when the project has a file of game code (`logic/` or a `.ts` beside a clip or a scene): the style's `sets` and `chars`. Without either, `basic`. A number format adds its own signs and the digits, whatever the sets are.
4. Always the space, and the characters of `also` fonts go to the **first** font in the row that has them.

| Set | Characters |
|---|---|
| `numbers` | `0-9`, `+ - . , : / % ( ) x ` and the space, `− ×` |
| `basic` | U+0020 to U+007E, `… ' ' " " – — • © ° €` (the curly quotes) |
| `latin` | `basic`, U+00A0 to U+017F, U+0218 to U+021B, U+1E80 to U+1E85, `ẞ ` |
| `greek` | `basic`, U+0384 to U+03CE |
| `cyrillic` | `basic`, U+0400 to U+045F, U+0490, U+0491 |

A combined letter (such as é) also needs the letters it falls apart into when the font builds it that way; `thin` handles this through the font's own tables.

## Making it smaller: thin.rs

```rust
pub enum How { Small, Thin, Whole }
pub fn thin(font: &[u8], need: &Need) -> (Vec<u8>, How)
```

**First try: `fontcull`.** It makes the smallest files, but in our trial it lost the kerning of a popular font (692 of 5,041 pairs were different), so its result is **used only if it is proven the same**.

**The proof, `fn same(a, b, need) -> bool`:** for each weight, lay out with `parley` every pair of needed characters (at most 200 characters, else those 200 that are used most, plus every pair that stands next to each other in the project's own words), and all of the project's own words. Widths, glyph places within 0.001 em, and outlines must be equal.

**Second: our own thinning.** It keeps all glyph numbers, so no layout table has to be changed:

1. Glyphs to keep: 0, those of the characters, all that `GSUB` can turn them into (`closure_glyphs` wants the **full set of lookup numbers**, not an empty one), and the parts of combined glyphs.
2. Write `glyf` and `loca` new, in the long form (`head` bytes 50 to 51 = 1), with nothing for all others. Empty their `gvar` data in the same way.
3. Leave as they are: `GSUB GPOS GDEF kern hmtx hhea maxp OS/2 cmap fvar avar HVAR MVAR name`. `name` must stay: a font without it is not found by parley.
4. Leave out: `post DSIG FFTM cvt fpgm prep gasp hdmx VDMX LTSH STAT meta`.
5. Put together with `write_fonts::FontBuilder::add_raw`, prove it as above.

Tried: Inter 880 KB became 157 KB compressed, Liberation Sans 411 KB became 45 KB, both without any difference.

**Third: the whole file.** Also for fonts with `CFF` outlines that fontcull fails on.

A weight range is kept whole; cutting ranges down is left out.

## The command

`strobe fonts [folder]` prints what an export would carry:

```
fonts/Inter.ttf   877 KB → 348 KB (157 KB packed)  112 characters: basic, ♥ ★ é
  Title: used in 4 scenes. Text that can change: {score}
fonts/Old.ttf     not used
```

It is an entry `fonts` in `TOOLS` (700), so MCP has it too. `--out <folder>` writes the small fonts there. `--json` gives the same as data.

## Missing characters

200 already reports missing characters of written text. Here `strobe check` also looks at the sets: "Title can change to Greek, but fonts/Bounce.otf has none of its letters." and "fonts/Bounce.otf lacks 3 characters of Title's sets: ő ű Ő". Put `needed.rs`'s set table in `strobe-player/src/text.rs` (`Set::chars()`), so that both can use it.

## Tests (tests/same.rs)

- `needed` on a small project: fixed words; a label from two instances and one passed on; a score with `numbers`; the same project with a `logic/` file.
- `thin` on `Inter.ttf` for `basic`: `same` is true, the size is under 400 KB, a character outside gives glyph 0 or nothing to draw.
- `same` finds a font from which `GPOS` was removed, so the proof is really one.
- With 400 and 800 needed, both are the same.
- Half a font: `Whole`, no panic.
- A text rendered with the whole and with the thin font is the same pixel for pixel (one test that uses the graphics card, in the way `strobe-gpu`'s do).

## Left out

Putting fonts into a game file (step 7), WOFF2 in exports (the game file is packed as a whole), cutting weight ranges, guessing which letters players will type.

## When you are done

- Quick check while working: `cargo test -q -p strobe-fonts`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
