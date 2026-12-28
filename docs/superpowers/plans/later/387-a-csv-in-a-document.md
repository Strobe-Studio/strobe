# A CSV shown in a document
<!-- dangle: depends=078,380 -->

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `docs/design/window.md` ("Writing"), `docs/design/sound-and-tables.md` ("Tables"), plans 078 and 380 (perhaps in `done/`). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`![[levels.csv]]` on a line of its own shows that table in the document, always as it is now. So a fact lives in one place, and the document still gives the overview.

Files: `src/markdown-table.tsx`, `src/markdown.tsx`, new `src/markdown-shown.ts`; `crates/strobe-core/src/check.rs`; the template's `documents` skill; `docs/design/window.md`; `Tables.test.tsx`.

## The line

```md
![[levels.csv]]
![[levels.csv | columns: number, mode, what_happens | where: kind=mission | rows: 10]]
```

- The file is found as `[[links]]` are: by its name in any folder, or by its path.
- `columns`: which, in this order. `where`: only rows whose cell is exactly this; several with `,` all have to hold. `rows`: at most so many. Each may be left out.
- Everywhere else in Markdown it is a harmless line of text.

## In the window

- Drawn as a table of 078, with the file's name in grey above it, and "10 of 37 rows" when not all are there. Pressing the name opens the file; pressing a cell opens it at that cell. **It is not changed here.**
- Names of columns are shown with spaces for `_` and a capital. Formulas show their results (370).
- It follows the file: a change by anyone shows within a second.
- Without `rows` at most 50 are shown, with "Show all 213".
- A mistake stands in its place, in words: "There is no levels.csv", "levels.csv has no column called mood. It has: number, name, mode."

## Beside the window

- `strobe check` reports the same mistakes with file and line.
- 390's "Used by" counts these lines.
- The `documents` skill gets one example, below the rule that a fact lives in one place.

## Tests

- Reading the line: each part, all together, spaces, a name with a space, an unknown word (named as a mistake).
- `check`: no file, no column, a `where` that fits no row (a note).
- Window: shown, changed from outside, pressed, a mistake; a picture of a table with a long column.
- A CSV of 5,000 rows does not slow typing in the document.

## Left out

Changing cells in the document, sums and charts, other kinds of files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core check` and `bin/hidden nsh test --target linux Tables.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
