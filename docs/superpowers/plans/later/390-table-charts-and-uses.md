# Charts, where a table is used, and lost formulas
<!-- dangle: depends=385 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A table shows how its numbers grow over a named value, says who uses it, and notices when another program replaced its formulas by results. It carries out the rest of "Tables" in `docs/design/sound-and-tables.md`. Picture: the chart in `ui-mockup.html#data`.

Files: `crates/strobe-table/src/work.rs`; new `crates/strobe-core/src/charts.rs`, new `src/uses.rs`, `tables.rs`, `check.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, `src/numbers.tsx`, `src/table.tsx`, new `Chart.test.tsx`; the template's `project-layout` skill.

## The chart

```rust
/// The cells' values while a name goes from one number to another. Nothing in the book changes.
pub fn curve(&self, cells: &[(String, usize, usize)], over: &str, from: f64, to: f64, steps: usize) -> Vec<Vec<Option<f64>>>
```

It works out only what the cells need. At most 200 steps, whole ones when the name's `step` is whole. A mistake at a step is a gap in the line.

**In the panel,** under "Try the numbers": the section **Chart**, 220 points high, with nsh's `Plot` and `Line` (`nsh/base/plot`).

- It shows the selected cells that are worked out, at most 6, over the name that was moved last, at first the first one. With nothing fitting selected: "Choose cells with a formula to see how they grow."
- Title: "Damage by level" (the column's name and the name in lower case, with a menu to choose another name). When all cells are from one column, each line has its row's first cell as its name; else "Rubber ball, damage".
- Colours in this order: `#ffcf3f #22c55e #8fb4ff #f472b6 #f97316 #a78bfa`. Lines of 2 points, no dots. The names stand at the right ends of the lines, in the lines' colours, moved apart when they would touch; no box with a legend.
- Three or four quiet lines across with numbers at the left, and the range below. The scale starts at 0 unless a value is under it.
- An upright thin line stands at the value in use. Drag it, and it is the same as moving the slider.
- Pointing at it shows all values there: "LEVEL 12: Rubber ball 34, Beach ball 30.4".

**Keep this chart:** a small pin at its top right. Kept ones are in `data/charts.json` and stay in the panel whatever is selected, one below the other:

```json
{"strobe":1,"charts":[
{"title":"Damage by level","table":"data/items.csv","column":"damage","rows":["Rubber ball","Beach ball"],"over":"LEVEL","from":1,"to":50}]}
```

- Rows are named by their first cell, so a chart outlives moved rows; `rows` left out is the first 6. A row that is gone is left out, and the chart says "Bowling ball is no longer in items." `from` and `to` left out: the name's own.
- Double click on the title renames; the pin takes it away. Undo works with Ctrl+Z while the panel has the focus.
- `strobe check` reports charts whose table, column or name is gone. Renaming a column (380) changes the charts too.

## Used by

The section **Used by** at the end of the panel, for tables, and for the names' table row by row:

```rust
pub struct Use { pub path: String, pub line: Option<u32>, pub how: &'static str, pub words: String }
pub fn uses(project: &Project, table: &str) -> Vec<Use>
```

| Found in | How |
|---|---|
| Other tables | `enemies!…` in a formula, through 370's reader, not by searching for text |
| Documents | `[[items.csv]]`, `[[data/items.csv]]`, or `data/items.csv` in the text |
| Scenes, clips and boards | `{LEVEL}` in texts, for names |
| Code (`.ts`) | `table("items")` with either kind of quotes, and for the names' table the names as whole words |
| Charts | `data/charts.json` |

One row for each file: icon, name, and in grey "3 formulas" or "line 12". Press to open it there; a document or code at its line, a table at its cell. Use the look of "Used in" on the sound page (320), and `Shelf` (100) for what scenes and clips hold.

It is worked out in the background when the tab comes to the front and after saves. 2,000 files under 300 ms; print it.

## Lost formulas

Excel and LibreOffice replace formulas by results when they save a CSV. When a table is read again after an outside change, compare it with what the editor knew: a cell that had a formula and now has a plain value, in the same row (by the first cell, else by place) and column, is **lost**. When 1 or more are lost and the file has fewer formulas than before:

- A bar at the top of the page, like the conflict bar: "Another program replaced 12 formulas by their results. **Put them back** / **Keep the results**".
- Put them back writes the formulas into the new file, and keeps all other changes that came from outside, also new rows. Cells whose value differs from what the formula gives now are listed in the bar's second line: "2 of them had been changed by hand: F4, F7." Those stay as they came.
- One undo step. Keep closes the bar.

An outside change of one formula to a number by an agent also looks like this. So the bar shows only when at least 3 are lost or all of them are; fewer are taken over silently.

The editor must know the last formulas also after a restart: keep them for each table in the window's own storage folder, not in the project (look at where `Storage` and other lasting things of the window are), with the file's stamp. Without them, nothing is said.

## Tests

- `curve`: against single calculations; a gap at a division by 0; the book is as before.
- `charts.rs`: round trip, a missing row, renaming a column.
- `uses`: each line of the table, and what must **not** be found (`items2`, `{LEVELS}`, words in code comments may be found).
- Lost formulas: save a table through LibreOffice's way by hand (a CSV with results), with one changed number and one new row; put back; compare with the file expected.
- Window (`Chart.test.tsx`): choose two cells, picture of the chart; drag its line; pin it; choose something else, it stays; the bar for lost formulas, picture, Put them back.
- Look at the picture beside `ui-mockup.html#data`.

## Left out

Charts of columns and slices, charts in documents, a history of a table, sharing tables between projects.

## When you are done

- Quick check while working: `cargo test -q -p strobe-table -p strobe-core` and `scripts/hidden.sh nsh test --target linux Chart.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
