# Lists of numbers in old scripts become tables
<!-- dangle: depends=587 -->

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Tables"), `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/old_map.rs` (587: its readers and recipes) and `crates/strobe-table` (370).

## Goal

Old games keep guns, ranks, classes and prices as nested lists without a word about what each number means: `var guns:Array = [[3, 40, 1.5, "Rifle", 0], …]`. They become a `.csv` with column names in `data/`, so that a person can turn the numbers and a game reads them (545).

Files: new `crates/strobe-cli/src/old_table.rs`; `src/old_map.rs` (its readers made reachable), `main.rs`, `tools.rs` (tool `import_table`); new `crates/strobe-cli/tests/old_table.rs`; the template's skill for tables.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Finding them

`strobe import-table <project> --find`, with 587's readers:

```
1  scenes/main.as:87     guns       24 rows of 8     numbers, one text (column 7)
2  scenes/main.as:128    ranks      13 texts
3  scenes/main.as:1677   e0 … e12   13 things with the same 9 properties
```

- Nested lists whose rows are equally long, or nearly: a short row is filled with empty cells and named in the notes.
- One list of texts or numbers: a table with one column. Several lists of the same length whose names are used with the same index in the scripts are shown together: "names, prices and icons are asked with the same number".
- **Things built one after another:** `e0.prototype.health = 5;`, `t4.walk = true;`, or the same names set in `case 0:`, `case 1:`. One row for each, one column for each property.
- Lists with only 0 and 1, or rows as many as columns, may be maps: "looks like a map, see import-map".

**What a column means** is for the reader to find out, and this helps: `--columns 1` lists for each column its smallest and largest value, how many differ, and every line where the scripts ask for it (`guns[…][3]`), at most 8, with file and line. Names of variables it is put into are given as guesses: "column 3: into `damage`, `dmg`".

## The recipe

`references/flash/tables/guns.recipe.json`:

```json
{ "from": "scenes/main.as", "take": "guns", "to": "data/guns.csv", "number": "old",
  "columns": ["power", "range", "steady", null, "shots", "weight", "name", "special"],
  "yesno": ["special"], "name": "name" }
```

- `--guess` writes a first one with `c0`, `c1` … and the guesses above, marked with `?`. A name with `?` stops the import: "Column 3 is called damage? in the recipe. Take away the ? when it is right." So nothing is passed on as known that is not.
- `null` leaves a column out, with a note. More or fewer names than columns: an error with both numbers.
- `number`: the first column holds the row's old number, so that a `5` in an old level or script can be looked up. Left out: no such column. Rows are never sorted and never dropped, also not row 0 with "None".
- `name`: the column that names a row. The same name twice: a note.
- **Cells that are no plain value** (`random(4) + 1`, a name, a call): the cell gets the text as written, never a result, and the notes list it: "e4, column l: random(4)+1 needs a decision". A text that begins with `=` gets `'` before it, or the table would take it for a formula. Constants with a fixed value in the same file are looked up.
- For things built one after another, `take` is `e*` and `columns` a list of old and new names.

Written with `strobe-table`'s own writer. A table somebody changed since: only with `--again`.

**Joined to the pictures:** when a choice of 578 has as many options as the table has rows, the output says so ("hand has 24 looks, guns has 24 rows: the same order?"). A person or an agent then writes the names into `choices.csv`.

## Tests

- Nested lists over many lines, with comments, texts with commas and brackets, negative numbers, `true`, a comma too many at the end, a missing row end.
- A short row; a list of texts; three lists asked with the same number; things with `prototype`; `case`.
- `--columns`: the lines that ask for column 3, also `guns[a.w][3]`.
- A recipe with `?`, with too few names, with `null`. A cell with `random`. A text `=1`.
- The table read back with `strobe-table`: every value equals the one in the list, counted cell by cell.
- Nested 100,000 deep, a list of a million numbers: refused or done, no panic.

## Left out

Working out expressions, guessing names without a sign in the scripts, formulas (the maker writes them), putting tables back into old scripts.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test old_table`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
