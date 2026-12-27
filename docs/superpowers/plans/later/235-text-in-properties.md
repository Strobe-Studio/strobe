# How a text looks, in Properties
<!-- dangle: depends=230 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

With a text selected, or while writing in one, Properties shows its words, style, size and alignment. Clips and scenes get settings that hold words. It carries out "Text is a shape" and "Text that changes" in `docs/design/text-and-boards.md` for the window. Picture: `ui-mockup.html`, a scene with a text selected.

Files: `crates/strobe-core/src/editor.rs`, `tests/text.rs`; `src/studio.ts`, `src/properties.tsx`, `src/settings.tsx` (from 120), `src/writing.tsx`; `docs/design/window.md`; new `Letters.test.tsx`.

## The engine

| Command | Does |
|---|---|
| `{"do":"letters","style":"Title"}` | Style of all selected texts. Their `letters` go, except `align` and `valign`. |
| `{"do":"letters","size":32,"align":"center"}` | Sets parts of `letters`. `null` takes one back to the style. |
| `{"do":"letters","fit":"wrap"}` | `wrap`, `line` or `shrink`. The box is set to the size the text has now, so nothing jumps. |
| `{"do":"text_setting","id":"shape-4"}` | Makes the words a setting, see below. |

- Each gets its line in `EXAMPLES` (700).
- A value equal to the style's is not stored.
- They work while writing too: the whole text changes, the cursor stays at its letter, and it is part of the same undo step.
- For `"fit":"line"` only `x` and `y` can be dragged. Pulling a corner of such a text sets `letters.size`, as a drawn thing would scale. Pulling a side of a wrapping text sets `w` and keeps the size.
- `state()` for a selection of texts: `text: {id, words, shown, style, letters, fit, missing}`; mixed values are `null`.

## Properties

With only texts selected, the section **Text** stands above Color:

- **Words:** a field with several lines (up to 4 shown). It sends `write`; one stay in the field is one undo step. While somebody writes on the stage it follows, and the other way round.
- **`{ }`**, "Show a value", at the field's corner, when there is something to show: a menu of names with what they show now (new in `state()` of `editor.rs`, for a selected text: `text` as written, `shown`, and `names: [{name, from: "setting" | "table", shows}]`). It puts `{score}` where the cursor is: on the stage while writing there (`type`, then the focus goes back to the stage), else in the field.
- **Style:** a menu with the project's styles, each name in the interface's font with its size in grey, then a line and "Edit styles" (left out until 245).
- **Size, Line, Spacing:** scrub numbers. A value that differs from the style has a small dot before its label; pressing the dot takes it back ("Back to the style").
- **Weight:** a scrub number, only for a font with a range.
- **Align:** three icon buttons for left, centre, right and three for top, middle, bottom.
- **When it is long:** "Wrap", "One line", "Make smaller".
- When letters are missing: "Inter does not have 漢 字" in the warning colour.

In a clip, a line under Words: a button "Make it a setting". It takes the words out into a setting of type `text`, named `label` (or `label2`…), and writes `{label}`. One undo step.

## Settings that hold words

The `text` field of an instance's settings (120) gets several lines when the default has a line break, and the stage follows **while typing**; the whole typing is one undo step. Take out 120's remark that text shows nothing yet.

A scene's own settings (210) get the same list as a clip's: with nothing selected in a scene, the section "Settings" with name, type, default and Add, called "Values that change while playing". 120 left scenes out; its commands work on the open file, so this is only the window and letting a scene through.

## Tests

- Engine: setting the size of the style stores nothing. `wrap` to `line` and back keeps the place within 0.5. Pulling a corner of a one-line text by 2 doubles its size. "Make it a setting" and undo. Two texts with other sizes: the state says `null`; setting 30 sets both. `letters` while writing keeps the cursor's place and is one undo step with the words.
- Window: give a scene the value `score`, write "Score {score:,}" with the `{ }` button in the Words field, change the value and see it on the stage. Change the size and take it back with the dot. Change a button's label in its settings and see the stage follow with each letter.
- By hand, with `scripts/typing.sh` as the pattern: write on the stage, press `{ }`, go on typing without pressing the stage again.
- Look at pictures of the section in both themes, with a long style name and with mixed values.

## Left out

The styles panel (245), several looks in one text, a colour for single words.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test text` and `scripts/hidden.sh nsh test --target linux Letters.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
