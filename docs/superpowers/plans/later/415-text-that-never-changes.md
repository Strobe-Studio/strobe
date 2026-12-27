# Text that never changes is laid out when publishing
<!-- dangle: depends=410 -->

Read first: `AGENTS.md`, `docs/design/publish.md` ("Two players"), `docs/design/text-and-boards.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-player/src/text.rs` (200), `words.rs` (210), `grow.rs` (220) and `crates/strobe-publish/src/collect.rs` (410).

## Goal

Laying out text needs `parley`, about 600 KB in a web page, four times the rest of the player. A film with a title does not need it: its words are always the same. So publishing works their outlines out and puts them into `game.strobe`, and says in `needs` whether the game still has text that must be laid out while it runs. 420 and 440 make and choose the player by that. Nobody who makes a game has to decide anything.

Files: `crates/strobe-player/src/text.rs`, `art.rs` (`Library`), `lib.rs`; `crates/strobe-pack/src/lib.rs` (`KNOWN`); new `crates/strobe-publish/src/texts.rs`, `src/collect.rs`; new `crates/strobe-publish/tests/texts.rs`.

## How it looks the same

The shape stays a `text` in its scene. Nothing is turned into another kind of shape, so fill, outline, ties, turns, tweens, `inside` and the non-zero rule go through the same code as always. Only the **answer of `Fonts::lay`** comes from the file instead of being worked out:

```rust
/// Words, look, fit and size as one number: the same in every build and on every computer.
pub fn key(words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> u64;
impl Laid { pub fn to_value(&self) -> Value; pub fn from_value(v: &Value) -> Result<Laid, String>; }
impl Fonts { pub fn prepared(&mut self, list: BTreeMap<u64, Arc<Laid>>); }
```

- `lay` looks among the prepared ones first, then in its cache, then it lays out. **Without the feature `text` it stops after the first** and answers with nothing for the rest. `Laid`, `key`, `look`, the styles and `prepared` therefore move out of that feature; `parley` and `skrifa` stay in it.
- `key`: FNV-1a with 64 bits, written here in ten lines, over the words, every field of the look with its defaults filled in, `fit`, and the bits of the numbers. Rust's own hasher may change between versions. Two different texts with one key while publishing: treat the game as one that needs text.
- The file is `fonts/laid.json`: key in hexadecimal to `bounds`, `size` and the outline as a list of numbers. Write each `f32` in the shortest form that reads back as the same bits. `lines` is only for the editor and is left out.

## Which text is fixed

`pub fn fixed(…) -> Result<Prepared, Vec<Why>>` goes through every text of every scene and clip **that is packed**, also those that only code can add. A text is fixed when all of these hold:

1. It has no value in it: `pieces` (210) are all plain. `{label}`, `{score}` and named values are not fixed, even without code.
2. It is not in a clip that `grow`s (220), and it is not pinned to two opposite edges of a clip with `"resize": "pins"`: there its box depends on the instance.
3. Its layout is known for every frame. The same words, look, `fit`, `w` and `h` in all keys: one entry. A tween that mixes size, spacing or the box: an entry for each frame, worked out with the player's own tween; more than 600 for one text: not fixed. If the player draws between whole frames by now, a text with such a tween is not fixed.

Moving, turning, fading, colours, and ties of `fill`, `stroke`, `opacity` and `show` do not matter: they are not part of a layout. Code can change words only through values, which is point 1. Look whether that is still so; if code can by now set the words of a text shape directly, every text it can reach by name is not fixed.

## All or nothing

- **All texts fixed:** `fonts/laid.json` and `fonts/styles.json` are packed, **no font file**, and `needs` has no `"text"`. The laid file goes among the `ready` parts when the start scene has text.
- **One that is not:** all of it stays as 410 does it, with the smaller fonts, no `laid.json`, and `needs` gets `"text"`. No mixture: the larger player is there anyway, and one way is easier to trust.
- **Very much text:** when `laid.json` packed is larger than 600,000 bytes and the smaller fonts together, take the second way. It is the smaller download.
- No text at all: neither file, and no `"text"`.

`KNOWN` in `strobe-pack` gets `"text"`.

The report of 410 gets `text: "none" | "fixed" | "live"` and, for live, up to three reasons in words: "scenes/level.scene.json: score shows {score}", "library/Button.clip.json: words shows {label}". The command prints one line: "Text is laid out while it runs, because of score in scenes/level.scene.json and 2 more."

## Tests

- A project with a title, a wrapped paragraph, an outlined and a turned text, one with `shrink`, one with a second font, and a title whose size grows in a tween over 20 frames: `needs` is empty, no font is in the pack.
- **The same picture:** every frame of it painted from the pack by a player built **without** `text`, and from the project with it: vertices and indices equal byte for byte. Test the first in a small crate or a second `cargo test --no-default-features` in `scripts/test.sh`; look at how 200 tests without the feature.
- Each reason alone makes it live: `{score}`, a button with `{label}`, a clip that grows, a text pinned left and right, a tween of 700 frames. A text with `{{` is fixed. A tie of `fill` is fixed.
- A clip nobody shows, in a project with a `.ts` file, has `{x}`: live, since code can add it.
- `key` of three texts is written into the test as numbers.
- A damaged `laid.json`: an error in words, no panic. 1,000 letters: print how large the outlines are, packed.

## Left out

The two web players (420, 440), captions (they are the page's own text), making `parley` smaller, buttons whose label differs only from one instance to the next (they count as live).

## When you are done

- Quick check while working: `cargo test -q -p strobe-publish -p strobe-player`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
