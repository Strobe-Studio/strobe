# Tables in documents look like tables
<!-- dangle: depends=074 -->

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `docs/design/window.md` ("Writing"). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A Markdown table in a document is drawn as a table, and a cell is changed by pressing it. The file stays plain Markdown. Today its lines show as they are, with every `|`, in the font for code.

Files: new `src/markdown-tables.ts` (text only, no views), new `src/markdown-table.tsx`, `src/markdown.tsx`, `src/markdown-lines.ts`, `docs/design/window.md`, new `Tables.test.tsx`.

## Finding and writing them: markdown-tables.ts

```ts
export type DocTable = { from: number; to: number; cells: string[][]; align: ("start" | "center" | "end")[] };
/** Every table, by its lines. */
export function tables(lines: string[]): DocTable[];
/** One change, as lines from `from` to `to` to put there. */
export function change(lines: string[], table: DocTable, what: Change): string[];
export type Change =
  | { do: "set"; row: number; column: number; text: string }
  | { do: "add_row" | "remove_row"; at: number }
  | { do: "add_column" | "remove_column"; at: number }
  | { do: "align"; column: number; to: "start" | "center" | "end" };
```

- A table is a line with `|`, a line below made of `-`, `:`, `|` and spaces with as many cells, and every line with `|` that follows. Not inside a code block, nor in the settings at the top: `Lines` knows both.
- The outer `|` may be missing. `\|` in a cell is a `|` that belongs to the text. A row with too few cells is filled with empty ones, and one with too many keeps them: nothing is lost by looking.
- **`set` changes only its own line,** and in that line only its own cell. Other lines keep every space. A `|` that is typed becomes `\|`, a line break a space.

## Drawing: markdown-table.tsx

nsh's `Editor` takes `blocks` with `renderBlock`: a view of a given height beside a line. The table is such a block at its first line, and its lines are hidden.

- **Try this first, before anything else:** whether lines can be hidden while a block stands in their place (a fold, or rows without height through a decoration), and that the cursor goes over it with Up and Down without sticking. If they cannot be hidden, draw the document as several editors with tables between them only when undo over all of them still works in one row; otherwise stop, and report what nsh lacks.
- **Look:** the first row semibold on `bg-card`, thin lines between rows, none between columns, rounded corners, text of 14 points. Inside a cell bold, italic, code, links and `[[links]]` look as in the text: use `markdown-lines.ts`.
- **Widths:** by their content, from 48 to 320 points. When all fit in the text column, the table is as wide as it needs. When they do not, long texts wrap, and the table may grow over the text column up to the page's edges. Wider still: it scrolls sideways by itself.
- The height of a block has to be known. Measure the wrapped text (`onLayout`), and set it again when the page's width changes, without a jump of what is in view: `holding` in `markdown.tsx` does that for headings.

## Changing

- A press in a cell puts the cursor there, in a field that looks like the cell, with the Markdown as it is written. Leaving it or Enter saves; Escape takes it back. Each is one undo step of the document.
- Tab goes to the next cell, Shift+Tab back, Enter to the one below. Tab in the last cell adds a row.
- Right click: Row above, Row below, Remove row, Column left, Column right, Remove column, Align (left, middle, right), Copy as CSV, **Show as text**. With Show as text its lines are there as today, until the cursor leaves them.
- An empty line after `| a | b |` typed by hand and Enter: the line of dashes is added, and it becomes a table.

## Tests

`Tables.test.tsx`, and the functions of `markdown-tables.ts` through it, as `markdown-lines.ts` is tested today:

1. Find: a plain one, without outer `|`, with `\|`, two with one line between them, one in a code block (none), one with an uneven row, a line of dashes that is a rule (none).
2. Set a cell: the saved file differs in that one line only, with odd spacing in the others.
3. Type with Tab through a row, past the last cell; undo each step; add and remove rows and columns.
4. A change from outside while no cell is open shows; while one is open, what is typed is kept.
5. Pictures at 1500 and 1000 wide: a table of six columns with a long last one, and a short one. Look at them, in light and dark.
6. A document with 40 tables of 30 rows opens in under 300 ms.

## Left out

CSV files shown in a document (387), formulas, sorting, joined cells.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Tables.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
