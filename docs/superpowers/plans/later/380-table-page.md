# The table page
<!-- dangle: depends=370 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A CSV opens as a spreadsheet: cells, formulas, columns and rows, with undo, and the file stays a plain CSV. It carries out "In the window" of "Tables" in `docs/design/sound-and-tables.md`. Picture: `ui-mockup.html#data`.

Files: new `crates/strobe-core/src/tables.rs`, new `tests/tables.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, new `src/table.tsx`, `src/panes.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Table.test.tsx`.

Since this was written `src/pages.tsx` shows a CSV as a table to look at (`Table`, with the buttons Table and Text, and `Studio.table`). This page takes its place. Keep the button Text.

## The engine: tables.rs

`TableEditor` holds one file: its `Table`, the stamp, undo and redo. All open ones share one `Book` (370), which reads other tables from the project when a formula names them, and again when their stamp changes.

| Command | Does |
|---|---|
| `{"do":"set","cells":[[3,5,"=[@weight]*2"]]}` | `[row, column, text]`, any number, one undo step. Beyond the edge: the table grows. |
| `{"do":"insert_rows","at":3,"count":1}`, `{"do":"remove_rows",…}` | |
| `{"do":"insert_column","at":2,"name":"speed"}`, `{"do":"remove_column","at":2}` | |
| `{"do":"rename_column","at":2,"name":"mass"}` | Also in `[@…]` and `[…]`, here and in other tables that name it |
| `{"do":"move_rows","from":3,"count":1,"to":7}` | |
| `{"do":"fill","from":[2,5],"to":[9,5]}` | Copies the first cell down; addresses without `$` move along |
| `undo redo save reload overwrite` | As for scenes |

**When rows or columns move, formulas follow,** as in Excel: `C5` becomes `C6` when a row is put in above, in this table and in others (those files are changed too, and the answer names them). What was removed becomes `#REF!`. `[@…]` needs no change.

Rows the command did not touch stay byte for byte as they were (370). Saving works as for scenes: by itself, with the stamp, and a question when both sides changed.

`Studio.table(path)`: size, column names, kinds of columns, conflict, undo. `Studio.cells(path, from, count)`: `[raw, shown, kind, says]` for the rows that are seen; the window never gets the whole table. `Studio.runTable(path, command)`.

## The page: src/table.tsx

nsh's `DataTable` (`.nsh/types/nsh/base.d.ts`) with `dataStart` and `rowCount`, `cellSelectable`, `cellRangeSelectable`.

- **Top row,** 40 points: the cell's address in a small box ("F2"), then `=` and a wide field with what stands in the cell. At the right in grey the result of what is selected: "Sum 42, average 14" for several numbers.
- **The grid:** row numbers at the left, letters above the column names, both small and grey. Names semibold on `bg-card`. Rows of 28 points. Thin lines between cells, no frame around the table. Numbers to the right, in figures of equal width; text to the left; yes and no as a check box that can be pressed. A column is numbers when most of its cells are.
- **Cells with a formula** show their result in yellow, as in the mockup. A mistake is shown in the warning colour with its sign, and pointing at it, or choosing it, says the words under the top row.
- Widths follow the first 100 rows, from 60 to 320 points. Changed widths are kept in the window's `Storage`, not in the project.
- An empty row at the end and an empty column at the right: write there and the table grows.

**Writing:**

- Type on a cell to replace it, Enter or a double click to change it. Enter goes down, Tab to the right, with Shift back. Escape takes it back.
- While a formula is written, the cells it uses get coloured edges, in the colours of the words in the formula (six in turn). Pressing a cell puts `[@name]` for the same row, or its address. Pressing a cell in another table that is open beside it puts `enemies!B2`.
- After a letter: a small list of functions, columns and named values, with a short line on what each does. Enter or Tab takes it.
- The arrow keys, Shift, Ctrl and arrows, Page up and down, Home, End work as in every spreadsheet. Delete empties. Ctrl+C, X, V with tabs between cells, so it goes to and from Excel; copying gives results, and pasting within Strobe gives the formulas with moved addresses. Ctrl+D is Duplicate elsewhere; here it duplicates the row.
- The square at the corner of the selection fills down or to the right.
- Right click on a row or a column: put one in before or after, copy, remove, and rename for columns.
- Space, letters and arrows belong to the table while it has the focus, never to the stage beside it.

**The first row** is the names and stays in view.

**Two ways to see it:** View menu "Show as text" opens the code editor as before, for this file, until switched back.

`"Save results as"` in the File menu writes `to_values` to a place that is chosen.

A file under `levels/` with only single characters in its cells opens as a table too for now; the maps plans (910) decide about those.

## Tests

- `tables.rs`: each command and its undo; putting in a row moves addresses in two tables; renaming a column; fill with and without `$`; an outside change during an edit gives the question; saving changes only the rows it should (compare bytes).
- Window (`Table.test.tsx`): a small table made by the test. Open, picture; choose a cell and type; write `=[@weight]*2`, picture while writing; Enter, see the yellow result; a mistake and its words; Tab and Enter; put in a row; Undo; copy and paste of 2 by 2; the file on disk is a plain CSV with the formula in it.
- 50,000 rows: opens in under a second in a release build, scrolling to the end shows the last row, and only what is seen is asked for.

## The guide for agents

In the template's `project-layout` skill, a part "Tables": formulas in cells, `[@name]` rather than `C2`, `strobe table` to see results, never put a result where a formula was.

## Left out

Named values and sliders (385), charts and uses (390), sorting and filters, colours, cells over several columns, dates.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `bin/hidden nsh test --target linux Table.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".
