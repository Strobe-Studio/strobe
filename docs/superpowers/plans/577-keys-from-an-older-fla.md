# The maker's own keys and layers from an older .fla
<!-- dangle: depends=585 -->

Read first: `AGENTS.md`, `docs/design/library.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/flash/older.rs` (585), `flash/clips.rs` (584) and `keys()` in `flash.rs`, and `tween.rs` of `strobe-player`.

## Goal

A movement comes in as the maker made it: layers with their names, keys where they set them, their tweens and eases, their turning points. The drawings come from the `.swf`. **The `.swf` also decides:** every frame worked out from the keys is compared with the baked one, and what does not agree keeps the keys that `keys()` finds in the baked frames, as 584 made them. (581 finds better ones later.)

Files: new `crates/strobe-cli/src/flash/keys.rs` (reading), `flash/agree.rs` (comparing and pairing); `flash/older.rs`, `flash/clips.rs`, `flash/scripts.rs`; new `crates/strobe-cli/tests/older_keys.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Where this was found

Nobody has described this form. It was found by comparing files and holds for two versions of it, in five large files that have their `.swf`: about 7,000 keys, **one of which was not read**. In one of them all 3,862 parts of 28 movements lie within 0.2 pixels of the `.swf`. So nothing here is certain for a file nobody has seen, and that is why the `.swf` decides. Never guess beyond what stands here.

## The form: keys.rs

Take the streams `S` and `P` that are listed in `Contents` (585). All numbers are little-endian. A stream is a tree of Flash's own objects, one after another: for each layer, back to front, its keys in order; for each key first **the things on it, then its own data**; after all keys the layer's name. Do not read the tree. Find these three records by their fixed bytes, sort them by place, and walk once: things are gathered, a key takes what was gathered, a layer takes the keys.

`str` is a string as in 585 (`FF FE FF`, length, UTF-16).

**A thing** (an instance of a symbol):

| Bytes | Holds |
|---|---|
| 4 + 4 | `i32`: the turning point x, y in twentieths of a pixel, in the clip around it |
| `00 00` | |
| `13` or `16` | the version |
| 6 × 4 | `i32`: matrix a, b, c, d (65536 is 1), then x, y in twentieths |
| 2 + 2 | `u16`: first frame; 2 for a movie clip or button, 0 for a graphic |
| `01` | |
| 8 × 2 | `i16`: alpha times, alpha plus, then the same for red, green, blue. Times: 256 is 1. Plus: -255 to 255 |
| 1 | how the maker set the colour: 0 none, 1 brightness, 2 tint, 4 alpha. 3 was seen, not understood |
| 7 | the numbers of that setting; not needed |
| `FF FE FF 00` | an empty string |
| 2 | `u16`: the symbol, as in the stream's name `S 12 …` |
| `00 00` | |

**Its name:** after the symbol's two bytes come 9 bytes (version `13`) or 111 (version `16`), then `08 05 00 00 00 01 00 00 00`, 4 bytes, 8 zero bytes, a `str`, and a second `str`: that is the instance name. Where these bytes are not at that place, the name is unknown, which is not the same as empty. Graphics have none.

**The end of a key.** Find `FF FF FF 3F FF FF` or `FF FF FF 7F FF FF` followed by a `str`. The record stands before it, 18 bytes long, or 26 when the key has a sound. Try 18 first:

| Bytes | Holds |
|---|---|
| `1A` or `1D` | the version, with `13` and `16` above |
| 2 | `u16`: length in frames |
| 1 | 0 stands still, 1 motion tween, 2 shape tween, 3 the motion of Flash CS4 |
| 1 | flags, not needed |
| 2 | `i16`: ease, -100 to 100 |
| 11, or 19 | `00 00 00 00 01` and 6 more; or with a sound `u16` its number (not 0), `01 00` and 15 more |

- The `str` after the marker is the **frame's label**. Behind it come `05 00 00 00 01 00 00 00`, 4 bytes, 8 zero bytes and a `str`: **the frame's script.** So it is known now on which frame a script stands, and 585's files get `// ---- frame 13, layer "actions"` in place of "on a frame", in the order of the frames.
- Neither 18 nor 26 bytes fit: the whole layer is "not read".
- **A length of 0** stands at the beginning of many layers. It is no key. Pass over it, and keep what was gathered.
- The key's first frame is the sum of the lengths before it. Layers of different length are normal: a short one is empty at the end.

**A layer:** `00 00 00 80 00 00 00 80 00 00`, then `0B` or `0D` (the versions again), then a `str` at once: its name. It comes after its keys.

What the keys do **not** tell: drawings, texts, what a mask or guide layer is, full turns, filters. The `.swf` has them.

## What lies between two keys

For a key of kind 1 with exactly one thing, followed by one with exactly one thing: at frame `j` of `length`, with `t = j / length` and `s = -ease / 100`:

- `t' = t + s * (t - t * t)`. So -100 is `Out` (`t * (2 - t)`), 100 is `In`, 0 is `Linear`. The same holds for `ratio` in shape tweens (all 36 compared were right).
- Each axis of the matrix, `(a, b)` and `(c, d)`, for itself: its length and its angle run evenly in `t'`, the angle the short way round.
- The **turning point** runs straight from the first key's to the second's. The part stays fixed to it: its place in the part is worked out from the first key.
- Colour runs evenly.

Every other key stands still. Kind 3 is never worked out: its movement lies elsewhere. In three of the five files many movements are of this kind; they stay as 584 made them.

## Which clip is which: agree.rs

**Beginnings:** a symbol whose entry in `Contents` has the export or class name of a sprite (585's rule), and the scenes with the main timeline.

**From there on,** for a pair whose number of frames is equal: go through all frames. In each one the things of the `.fla` must be found among the placements of the `.swf`, **in the same order back to front**, each within the tolerance and with the same instance name. An empty or unknown name on either side does not count against it: Flash keeps a name over keys that lack it. Where found, the placed clip and the symbol are a new pair, and so on until nothing is left.

- A symbol of one drawing often stands in the `.swf` as the shape itself. That is a match too.
- Sprites or buttons of the `.swf` that no layer explains: the pair stays, and those keep 584's keys.
- **A clip that would get two symbols loses both,** and all pairs that hang only on it, with a note. In the five files this never happened.
- Kept for names (578): each pair, and how it was found ("placed in walk_front at 14 of 14 frames"). `library.csv` gets the name and `from` as `fla`, and the clip's file is called after it.

Two clips at the same place in one parent cannot be told apart by one frame. What moves tells them apart. If two orders fit, there is no pair.

**Tolerance:** each of the four corners of a part's box within 0.5 pixels, 0.25 for parts smaller than 20 pixels; opacity and colours within 0.02.

## What decides, for each clip

1. **The clip agrees** in all frames and all layers: layers with the maker's names, their keys, their tweens.
2. **Some layers do not agree,** or have a key of kind 3: only these keep the keys from the baked frames. A clip with 13 good layers does not lose them for one bad. The order back to front stays as in the `.swf`.
3. **Nothing agrees, or there is no pair, or no `.fla`:** the whole clip stays as 584 made it.

Never mix within one layer. In `library.csv` a column `keys`: `maker`, `some` or `baked`. Notes: "Movements: 61 clips have the maker's own keys, 4 in part, 9 were worked out from the frames", then the last two with the reason: "layer body, frame 7: 3.1 pixels away".

**Drawings, shape tweens and text** in a layer come from the `.swf`: what remains in a frame between two matched things belongs to the layer that stands there. A shape tween is one tween with the maker's ease when key, length and `ratio` agree.

**Written as Strobe's keys:** the `pivot` is the maker's turning point, so `between` gives the same line. An ease of -100, 0 or 100 is `Out`, `Linear`, `In`. Any other (-52, say) has no equal: keep the maker's two keys and halve the stretch, with an even tween in each part, until every frame is within the tolerance; the note says "ease -52 became 1 key more". A mirrored key is a cut. **Compare once more at the end,** with `shapes_at` on the finished clip against the `.swf`: that is the check that counts.

## Tests

**A helper** writes an older `.fla` (585's, with these records and other bytes between them) from movements in made-up numbers, and a second helper bakes the same movement into a `.swf`: every frame through the player's own `between`, places rounded to a twentieth of a pixel, matrices to 1/65536. Both versions, `13`/`1A`/`0B` and `16`/`1D`/`0D`.

- A walk of 5 parts in 15 frames with keys at 1, 5, 10 and 15: the same layers, names, frames, tweens and turning points; every corner within the tolerance in every frame.
- 300 made-up movements from a fixed seed, with eases from -100 to 100, turns, sizes, slants, fades: read exactly as written, compared within the tolerance after import.
- **The `.swf` wins:** one key in the `.fla` moved by 3 pixels: this layer comes from the frames, the others keep the maker's keys, and the note names frame and distance. A `.fla` with one frame more: the whole clip from the frames.
- Kind 3 in one layer; a layer with a damaged key; a length of 0 at the beginning; a key with a sound (26 bytes); a label; a layer that ends early; an empty key in the middle.
- Pairs: a character with no exported name but its outermost one, 3 movements, the same arm in all: every part gets its symbol, the arm once. Two parts that lie at the same place in one frame and move differently: told apart. Two that never differ: no pair. A clip that would get two symbols: none, with a note.
- Scripts stand under their frame, checked against the frames of `DoAction` in the `.swf`.
- A fade and a tint, compared with the `.swf`. (In the real files only a handful of colours could be compared, so this must be right here.)
- Bytes that look like a record inside a drawing: 2,000 streams with random bytes between the records, no wrong key gets through **both** reading and comparing. 5,000 damaged files: no panic.
- Without a `.fla` everything is as after 584.
- By hand, with a real file: the counts of the notes, and three movements looked at.

## Left out

Drawings, texts and sounds out of the `.fla`, the motion of Flash CS4 (kind 3), reading other versions than these two, folders of layers and of the library, an ease with a number in Strobe's format.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test older_keys`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
