# History in the window: before and after

<!-- dangle: depends=720,074 -->

Carries out "History" of `docs/design/agents.md`.

**Goal:** see what an agent or anyone else changed from outside, before and after, side by side, and put it back. For scenes, clips, pictures and texts. The steps are there since 072; takes (775) use the page again.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `crates/strobe-core/src/summary.rs` (`difference`), `ext/strobe-native/src/stage.rs`, `crates/strobe-core/src/history.rs` (072), `src/notes.tsx` (074).

## Files

New `crates/strobe-core/src/compare.rs`; `ext/strobe-native/src/compare.rs` (view `strobe/compare`) and `lib.rs`; new `src/history.tsx`, `src/compare.tsx`; `src/tabs.ts`, `src/commands.ts`, the footer, `src/files.tsx`; new `History.test.tsx` cases (the file is there since 072).

## The list

Command `history`, "History", in View; also in the dots menu of a file, then only for that file. A tab `strobe:history` with the steps of 072, newest first, by day: the time, "From outside", "You" or "Put back", and the files. A press on a file opens it before and after; the dots menu of a step has **Put all of this back**. No question is asked, for putting back is a step too; one line says "Put back. **Undo**".

The footer shows "3 changed" after something changed from outside, until the list was looked at; a press opens the list at that step. It never opens by itself and nothing blinks, for an agent may change files all day. A note that was answered (074) has **See what changed**, which opens the step nearest before the answer that touched its file.

## The engine's side

```rust
/// Two versions of one file, each read with the project as it was then.
pub struct Pair { pub path: String, pub before: Option<Version>, pub after: Option<Version> }
impl Pair { pub fn frames(&self) -> Vec<(u32, u32)>; pub fn list(&self) -> Vec<Difference>; }
```

- Each side reads its art, clips and pictures **as they were at that step**: `History::at(step)` gives a reader over the kept files, which a `Project` can be opened on (read only). For a take it is the take over the project (770). So a changed clip shows as changed in a scene that did not.
- `frames()`: the stretches of frames that look different. From `difference`, widened to the keys on both sides because of tweens; for changed clips, all frames that show them. Only the lists are compared, no pictures drawn.
- With frames put in or taken out, the two sides differ in length. `same(frame) -> frame` maps a frame of the left to the one on the right, from the moved keys that `merge.rs` finds.

The view draws one side; the page has two. Both take `frame`, `zoom` and place from the page, so they always move together.

## The page

A tab `compare:<step>:<path>` named "Bounce, before and after". It opens in the other pane, beside the list. Before is the step's; After is that step's or, by a menu, **Now**.

- **On top,** thin: Before and After as a pair; a menu with **Side by side**, **On top of each other** (a line in the middle to drag), **Blink** (one picture; hold B to see the one before). At the right "3 places", with arrows to the one before and the next (`[` and `]`).
- **Middle:** the two pictures. What changed has a thin yellow box around it on both sides, which fades out while playing.
- **Below:** one timeline without layers: the frames as a strip, changed stretches in yellow, the playhead, play and stop. Space, period, comma and the arrows do as in a scene.
- **At the right, in Properties:** the list from `difference` in words, by layer; a press goes to that frame.
- **Put back** for this one file at the top right. For takes the page that opens it brings its own buttons (775).

Pictures: the same without a timeline, with square pixels at 100% and above. Texts: the two versions as one column, removed lines red and struck through, added ones green, unchanged stretches of more than 6 lines folded; long lines show the changed words stronger (`similar`, version 3, Apache-2.0, is fine for this). Tables: rows as lines. Sounds: two players. A new or removed file: one side with a sentence in the other.

Both sides are only looked at. **Open the file** in the dots menu.

## Tests

1. `frames()`: a recoloured shape between two keys; a moved key; 7 frames put in; a clip that changed inside.
2. A change on frame 13 from outside: "3 changed" in the footer, the list, a press on the file; the page stands at that frame, both pictures are there and differ (read a pixel on each side, as other tests of the stage do).
3. One of two files put back: the other stays as it is; Undo. A clip that was changed in the same step shows its old look on the left.
4. A document with one changed word. Pictures at both sizes with `bin/hidden`; look at them.
5. A scene of 5,000 frames opens in under a second.

## Left out

Choosing single changes within a file, comparing three versions, names for versions, Git.
