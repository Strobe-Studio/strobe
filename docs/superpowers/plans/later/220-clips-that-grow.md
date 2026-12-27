# Clips that grow to fit their text
<!-- dangle: depends=068,190 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A button gets wider for a longer word, and a speech bubble taller for more lines, while pinned corners stay as they are. It carries out "Growing" in `docs/design/text-and-boards.md`.

Files: `crates/strobe-player/src/format.rs`, `settings.rs`, new `grow.rs`, `paint.rs`; `crates/strobe-core/src/editor.rs` (hits, bounds, one command); `src/studio.ts`, `src/properties.tsx`, new `Grow.test.tsx`; the template's `scenes` skill.

## The format

On the clip, `library/Button.clip.json`:

```json
"size":[200,60], "resize":"pins", "grow":{"text":"words","across":24}
```

A speech bubble, which has a fixed width and gets taller:

```json
"size":[300,80], "resize":"pins", "grow":{"text":"words","down":16}
```

| Field | Meaning |
|---|---|
| `text` | The id of a text shape that lies directly on a layer of this clip. |
| `across` | Room left of and right of the words. Its presence makes the clip grow in width. |
| `down` | The same above and below, for the height. |

- At least one of `across` and `down`. Numbers from 0. `grow` needs `"resize":"pins"`. The text needs `pin` `left` and `right` for `across`, `top` and `bottom` for `down`; otherwise it would not follow. Each mistake is an error with its remedy: "Button grows with words, so words needs \"pin\":[\"left\",\"right\"]."
- With `across` alone the text counts as if it had `"fit":"line"`. With `down` it wraps. With both, it goes on one line and the height is that of the line.
- `VERSION` stays 1. The field stands after `resize`.

## How large

```rust
/// The size an instance is shown at: its own, or larger when its words need it.
pub fn grown(clip: &Scene, instance: &Shape, values: &Values, library: &Library) -> [f32; 2]
/// The instance with that size, its pivot where it was.
pub fn placed<'a>(clip: &Scene, instance: &'a Shape, values: &Values, library: &Library) -> Cow<'a, Shape>
```

1. The words are `filled` with the instance's values (210) and laid out in the text's look. **The text on the clip's first shown frame decides,** so a button does not change its size between `up` and `over`. For a clip with the label `up` that is the first frame of `up`.
2. Needed width: words + 2 × `across`. Needed height: words + 2 × `down`. For `down` alone, first pin the text for the width the instance has, then wrap in that width.
3. The size is the larger of needed and the instance's `w` or `h`. So the instance's size is the smallest it gets, and all buttons in a menu can be equally wide unless one needs more.
4. `placed` moves `x` and `y` so that the instance's `pivot` (default the middle) stays where it was, also when it is turned. An instance that itself has `pin` in an outer clip is pinned first, then grown. When it is pinned to one side only, that side stays instead of the pivot.
5. Then `pinned` (060) lays out the clip for that size.

A clip that grows may hold a clip that grows: the inner one is worked out when it is drawn. **It does not push the outer one.** Only text makes a clip grow.

Tween: `w` and `h` are mixed first, then it grows. Words that change on a key jump.

## Who has to use placed

Search for every place that turns an instance's box into something: drawing, `hits`, the bounds for selecting, snapping and handles, `Laid` regions used by tests. They all ask `placed`. Drawn and pressed must never differ: one function, used by all.

Handles: pulling a side sets the instance's own `w`. While the words need more, the shape follows the pointer only once it is larger. The box shows the real size with a thin dashed line at the instance's own size when the two differ.

## Editor and window

- Command `{"do":"grow","text":"words","across":24}`, `"down"` the same, `"text":null` to stop. It works on the open clip, is one undo step, gets its line in `EXAMPLES` of `editor.rs` (067; a test there asks for it), and also sets `resize` and the text's missing pins, so it cannot fail on those rules.
- In Properties, with a text selected directly on a layer of a clip: a line **Grows with it** with a menu "No", "Wider", "Taller", "Both", and a scrub number "Room" (24 at first). In a scene the line is not there.
- With such an instance selected, the size fields show its own size, and below them, when it differs, the quiet words "Shown 312 wide, to fit its text".

## Tests

- Round trip. Each error with its message.
- "Go" and "Continue the adventure" in one clip: the first stays 200, the second is words + 48 within 0.5, and its middle is where the first one's is.
- A bubble with one and with five lines: the width is equal, the height is right, the tail pinned to the bottom is on the bottom edge.
- Pivot at the left edge: the left edge stays. A turned button: the pivot stays on the screen.
- An instance pinned right in a dialog grows to the left.
- `up`, `over`, `down`: one size, also when `down` has another text size.
- A press just inside the grown edge hits, just outside does not.
- `strobe-gpu/tests/picture.rs`: corners of the back shape are the same pixels in the small and the wide button.
- Window (`Grow.test.tsx`): in a clip choose Wider, go to the scene, type a long label in the instance's field, picture; undo.

## The guide for agents

In the `scenes` skill, under Settings: the button with `grow` as the example to copy, the bubble below it, and "do not guess widths for translations, let it grow".

## Left out

A clip that grows with something other than text, rows of buttons that push each other, a largest size.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Grow.test.tsx`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
