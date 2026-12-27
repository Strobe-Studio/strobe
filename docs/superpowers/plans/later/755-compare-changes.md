# Look at what changed, before and after

<!-- dangle: depends=750 -->

Carries out "Compare" of `docs/design/agents.md`.

**Goal:** a page that shows an agent's version of a file beside yours, for scenes, clips, pictures and texts. Takes (775) use it again.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `crates/strobe-core/src/summary.rs` (`difference`), `ext/strobe-native/src/stage.rs`, `src/agents.tsx`.

## Files

New `crates/strobe-core/src/compare.rs`; `ext/strobe-native/src/compare.rs` (view `strobe/compare`) and `lib.rs`; new `src/compare.tsx`; `src/agents.tsx`, `src/tabs.ts`; `Agents.test.tsx`.

## The engine's side

```rust
/// Two versions of one file, each read from its own project folder.
pub struct Pair { pub path: String, pub before: Option<Version>, pub after: Option<Version> }
impl Pair { pub fn frames(&self) -> Vec<(u32, u32)>; pub fn list(&self) -> Vec<Difference>; }
```

- Each side reads its art, clips and pictures from **its own** folder, so a changed clip shows as changed in a scene that did not.
- `frames()`: the stretches of frames that look different. From `difference`, widened to the keys on both sides because of tweens; for changed clips, all frames that show them. Only the lists are compared, no pictures drawn.
- With frames put in or taken out, the two sides differ in length. `same(frame) -> frame` maps a frame of the left to the one on the right, from the moved keys that `merge.rs` finds.

The view draws one side; the page has two. Both take `frame`, `zoom` and place from the page, so they always move together.

## The page

A tab `compare:<agent>:<path>` named "Bounce, compared". The agent's row of a changed file opens it in the other pane.

- **On top,** thin: Before and After as a pair; a menu with **Side by side**, **On top of each other** (a line in the middle to drag), **Blink** (one picture; hold B to see the one before). At the right "3 places", with arrows to the one before and the next (`[` and `]`).
- **Middle:** the two pictures. What changed has a thin yellow box around it on both sides, which fades out while playing.
- **Below:** one timeline without layers: the frames as a strip, changed stretches in yellow, the playhead, play and stop. Space, period, comma and the arrows do as in a scene.
- **At the right, in Properties:** the list from `difference` in words, by layer; a press goes to that frame.
- **Drop** and **Keep** for this one file at the top right. Keep for one file leaves the others waiting (`picks` gets a value for "not now"; add it to `keep`).

Pictures: the same without a timeline, with square pixels at 100% and above. Texts: the two versions as one column, removed lines red and struck through, added ones green, unchanged stretches of more than 6 lines folded; long lines show the changed words stronger (`similar`, version 3, Apache-2.0, is fine for this). Tables: rows as lines. Sounds: two players. A new or removed file: one side with a sentence in the other.

Both sides are only looked at. **Open mine** and **Open theirs** in the dots menu; theirs opens as a tab that says "In Bounce timing's copy" and cannot be edited.

## Tests

1. `frames()`: a recoloured shape between two keys; a moved key; 7 frames put in; a clip that changed inside.
2. With the fake agent: a change on frame 13, open the row, the page stands at that frame, both pictures are there and differ (read a pixel on each side, as other tests of the stage do).
3. One of two files kept: the other still waits.
4. A document with one changed word. Pictures at both sizes with `scripts/hidden.sh`; look at them.
5. A scene of 5,000 frames opens in under a second.

## Left out

Choosing single changes within a file, comparing three versions, comparing with older days.

Done when: `scripts/test.sh`
