# Put two people's changes together

<!-- dangle: depends=068,190 -->

Carries out the last part of "An agent's own copy" in `docs/design/agents.md`. Takes (770) use it for hand edits.

**Goal:** given a file as it was, as I have it and as an agent has it, make one file with both changes, or say exactly what clashes. An engine module with tests; nothing uses it yet.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-player/src/format.rs` (all of `Scene`, `Layer`, `Key`, `Shape`; groups and `inside` lists), `crates/strobe-core/src/summary.rs` (`difference`).

## Files

New `crates/strobe-core/src/merge.rs` and `crates/strobe-core/tests/merge.rs`; `crates/strobe-core/Cargo.toml` with `diffy = "0.5"` (MIT or Apache-2.0); `lib.rs`.

## What it offers

```rust
pub enum Side { Mine, Theirs }
pub struct Clash { pub says: String, pub place: String }          // "Frame 13 on Ball: ball, height"  and  "layer-2/13/ball/h"
pub enum Merged { Same, Done(Vec<u8>), Clashes { best: Vec<u8>, clashes: Vec<Clash> } }

/// was: the file both started from. None means that there was no file, or that it was removed.
pub fn merge(kind: &str, was: Option<&[u8]>, mine: Option<&[u8]>, theirs: Option<&[u8]>, prefer: Side) -> Merged;
```

`kind` is what `project::kind` says. `best` is the merged file with every clash decided for `prefer`, so a caller can offer both choices by calling twice.

## The simple cases, first and for every kind

| was, mine, theirs | Result |
|---|---|
| mine equals theirs | `Same` |
| mine equals was | theirs |
| theirs equals was | mine |
| one side removed it, the other changed it | a clash: "You changed it, and it was removed on the other side." |
| no `was`, two different new files | a clash; never mixed |

Compare scenes by what they mean, not by their bytes: `Scene::parse` both and compare, so a file written with other spaces is not a change.

## Scenes and clips

Walk the three versions together. Every value is decided by the same rule: **changed on one side only: take that. Changed on both to the same: take it. Changed on both to different values: a clash.**

- **The file's own fields** (name, size, fps, length, background, and any others the format has): one by one.
- **Lists of things with ids** (layers, shapes in a key, shapes inside shapes; settings by name): matched by id. Added on one side: added, after the neighbour it has there. Removed on one side and unchanged on the other: removed. Removed on one side and changed on the other: a clash. Order: when only one side reordered, take its order; when both did, take mine and put new things after the neighbour they had. An order is never a clash.
- **Keys:** matched by `at`. When one side inserted or removed frames, all later keys of that layer have moved by the same number. Find this first: when every key of a layer after some place has moved by one constant and is otherwise the same, treat it as **one** change "7 frames were put in after 24", apply it to the other side's keys, then go on. Without this, one inserted frame would clash with everything after it.
- **Shapes:** field by field: x, y, w, h, rot, fill, and so on. `points` of a path are one value together with w and h. `inside` is a list of its own.
- **New ids that collide:** both sides added a shape with the id `shape-9` that are not the same shape. Theirs gets a new id everywhere in the scene, in every key it occurs in on their side and not in `was`.
- **Lists without ids** (captions, labels, sounds): matched by `at`, sounds by `src` and `at`.
- The result goes through `Scene::check`. If it fails, for example because a clip would contain itself, that is one clash for the whole file, and `best` is the preferred side unchanged.

Do not go over the JSON as text. Write one generic walk over `serde_json::Value` with a small table that says which lists are matched by which field (`layers: id`, `keys: at`, `shapes: id`, `inside: id`, `captions: at` …). Then boards, maps and rule cards, which have the same manner of format, work by adding a line to the table. The special rule for moved keys comes before the walk. Unknown objects are merged field by field, unknown lists are one value.

The table is chosen by `kind`: `scene`, `clip` and, when they exist, `board` and `map`. A map's `rows` and `heights` are merged character by character when all three have the same size, else they are one value. Other `.json` files use the generic walk with "`id` if every item has one".

## Text

Documents, code, tables and other text: `diffy::merge` on lines. Line ends: keep mine. For clashes do not leave the marks `<<<<<<<` in `best`: take the preferred side of each part. Each clash says the line: "Line 12: \"Two frames\" and \"Three frames\"" (cut to 60 letters each).

## Everything else

Pictures, sounds, fonts: a clash when both changed. `.pixels.json` and its PNG files belong together: a function `together(path) -> Vec<String>` names the files that must be decided as one (the sheet, the JSON, the layers), if pictures with layers (plan 660) exist by now.

## Tests

In `tests/merge.rs`, with small scenes built in the test:

1. Mine moves the ball on frame 1, theirs recolours it on frame 1: both, no clash.
2. Both move it to different places: one clash, whose text names frame, layer, shape and field; `best` is right for both preferences.
3. Mine inserts 7 frames after 24, theirs changes the shape on frame 40: the change is on frame 47.
4. Both insert frames at different places on one layer: right, or one clash for that layer, never a scene with mixed-up keys.
5. Theirs adds a layer between two, mine renames the one below.
6. Both add `shape-9`: two shapes in the result, with different ids, and theirs still tweens between its two keys.
7. Theirs puts two shapes into a group, mine recolours one of them: the color ends up inside the group, or it is a clash. Never a lost change. Say which you did.
8. A document: two paragraphs changed, one on each side. The same line on both sides: a clash.
9. **At random:** 2,000 times, start from a scene, apply 1 to 5 random editing commands on each side, and merge. Always: the result loads; with an unchanged side the result is the other side; swapping the sides and the preference gives the same scene, new ids and order aside. Use a small random function with a printed seed, no new crate.

## Left out

The window, copying projects, asking the user (755), three or more sides at once.

Done when: `cargo test -q -p strobe-core` and `scripts/test.sh`
