# Tables with formulas: the engine
<!-- dangle: depends=360 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A small engine reads a CSV with formulas in its cells, works them out, and writes back only what changed. Games will use it too. It carries out "Tables" in `docs/design/sound-and-tables.md`.

`crates/strobe-table` with `csv.rs` is there since 545: it reads and tells numbers from text. Here it learns to write, and gets formulas. Maps (910) and games (545) use `Table::read`, `raw` and `plain`; these stay.

Files: `crates/strobe-table/src/lib.rs`, `src/csv.rs`, new `src/formula.rs`, `src/work.rs`, `tests/table.rs`; `crates/strobe-cli/Cargo.toml`, `src/tools.rs`, `src/main.rs`, `tests/table.rs`.

## The crate

`strobe-table`, **Apache-2.0**, no dependencies, no files and no threads: texts in, values out. It must compile for `wasm32-unknown-unknown` and must not depend on `strobe-core`. Existing engines were looked at: `ironcalc_base` and `formualizer` carry a whole workbook, `evalexpr` is AGPL, and none knows column names in a CSV.

## The file

```csv
name,kind,weight,bounce,price,damage
Rubber ball,ball,10,1.0,5,=C2*D2+LEVEL*2
"Beach ball, big",ball,4,1.6,15,=[@weight]*[@bounce]+LEVEL*2
```

- **csv.rs** reads RFC 4180: commas, or tabs for `.tsv`, or semicolons when the first line has more of those than commas; quotes, doubled quotes, line breaks in quotes; a byte mark at the start; `\r\n` or `\n`; rows of unequal length. It remembers for each row its **exact text**. `to_text` gives untouched rows back byte for byte, writes changed ones with quotes only where needed, and keeps the file's own line ends, separator and last line end. Never an error: every text is a table.
- The first row has the column names. A name used twice counts for the first one.
- A cell is a **formula** when it starts with `=` and has more after it. `'=` at the start is text beginning with `=`.
- Else a **number** when all of it is one: `12`, `-0.5`, `1e3`. Not: `007`, `1,5`, `+4`, `1_000`, spaces around it, `NaN`. Else `true` or `false` in any case (yes or no), empty, or text.

## Formulas: formula.rs

Numbers have a point, arguments commas, text `"…"` with `""` inside. From strong to weak: `%` after a number, `^`, minus in front, `* /`, `+ -`, `&`, `= <> < > <= >=`. As in Excel, `-2^2` is 4. Capital letters do not matter in functions and column names; in named values they do not either.

| Written | Means |
|---|---|
| `C2`, `$C$2` | A cell. Row 1 has the names. |
| `C2:D6` | An area |
| `[@weight]` | This row's cell in the column weight |
| `[weight]` | The whole column, without its name |
| `LEVEL` | A named value |
| `enemies!B2`, `enemies!B2:B9`, `enemies![health]`, `enemies!health` | Another table, by file name without folder and ending. The last two are the same. |
| `'big enemies'!B2` | A file name with spaces or dashes |

A column name with `]` in it is written `[@a']b]`. Something like `LV2` is always a cell; a named value may not look like one.

**Functions:** `SUM MIN MAX AVERAGE COUNT COUNTA ROUND ROUNDUP ROUNDDOWN FLOOR CEILING INT ABS MOD POWER SQRT EXP LN LOG LOG10 PI SIGN IF IFS AND OR NOT IFERROR SUMIF COUNTIF AVERAGEIF VLOOKUP XLOOKUP INDEX MATCH LEN LEFT RIGHT MID UPPER LOWER TRIM CONCAT TEXTJOIN VALUE`, with Excel's meaning, also where that is odd (`MOD(-1,3)` is 2, `ROUND` goes away from zero at a half). And one of ours, `CLAMP(x, low, high)`. No `RAND`, `NOW` or `TODAY`: a table must give the same each time.

**Mistakes** are values that pass on, with Excel's sign and our own words:

| | Says |
|---|---|
| `#NAME?` | "There is no column wieght. Did you mean weight?" |
| `#REF!` | "enemies has no row 20." or "There is no table enemys." |
| `#DIV/0!` | "Divided by 0." |
| `#VALUE!` | "Rubber ball is not a number." |
| `#N/A` | "Nothing found for sword." |
| `#LOOP!` | "damage needs price, and price needs damage." |
| `#ERROR!` | "A ) is missing at the end." |

Empty counts as 0 in sums and as "" in text. An area skips text and empties. A formula with an area where one value belongs is `#VALUE!`.

## Working out: work.rs

```rust
pub enum Value { Empty, Number(f64), Text(Arc<str>), Yes(bool), Wrong(Wrong) }
pub struct Table { /* rows */ }
impl Table {
    pub fn read(text: &str) -> Table;  pub fn to_text(&self) -> String;
    pub fn rows(&self) -> usize;  pub fn columns(&self) -> usize;
    pub fn raw(&self, row: usize, column: usize) -> &str;          // row 0 has the names
    pub fn set(&mut self, row: usize, column: usize, raw: &str);
}
/// Several tables and the named values, worked out together.
pub struct Book { … }
impl Book {
    pub fn put(&mut self, name: &str, table: Table);
    pub fn names(&mut self, names: BTreeMap<String, f64>);
    pub fn value(&self, table: &str, row: usize, column: usize) -> Value;
    /// By the first column: value_at("items", "Rubber ball", "damage").
    pub fn value_at(&self, table: &str, row: &str, column: &str) -> Value;
    pub fn needs(&self, table: &str) -> Needs;                      // names and tables it uses
}
```

- Worked out when asked and kept; after a change, only what depends on it is forgotten. Loops are found, also through other tables. No recursion on the program's stack: 100,000 cells may depend on each other in a row.
- Numbers are `f64` and shown with at most 10 significant digits: 0.1 + 0.2 is 0.3 on the screen and in `to_values`.
- `pub fn to_values(&self, table) -> String`: the table as a CSV with results in place of formulas.
- `value_at` and `names` are there for games: they can change `LEVEL` while they run. Function names of the later `table("items")` are in `docs/design/game-code.md`; keep the first column as the way to find a row.

## The command

```sh
strobe table data/items.csv                      # results as plain CSV
strobe table data/items.csv --set LEVEL=10       # with another value
strobe table data/items.csv --at damage          # one column, one row per line
strobe table data/items.csv --formulas           # which cells hold what, and their results
```

It is an entry `table` in `TOOLS` (700), with `set`, `at` and `formulas` as input, so MCP has it too. It finds the project from the file's place, reads the other tables named in formulas from `data/` and `levels/`, and the named values from `data/names.csv` (`name,value,…`; the plan 385 has the rest of it). Mistakes go to stderr as "data/items.csv F3: Divided by 0." and the exit code is 1.

## Tests

- **csv.rs:** byte for byte back for: quotes, line breaks in cells, `\r\n`, no last line end, a byte mark, semicolons, uneven rows, an empty file. One cell changed: only its row differs.
- **formula.rs:** a table of formulas with their results, at least 120 lines, each function with an ordinary and an odd case; each mistake with its words. Compare the ordinary ones with LibreOffice by hand once, and note in the test where the numbers come from.
- **work.rs:** a loop of 1, of 3, through 2 tables; a change recalculates what depends on it and nothing else (count it); 100,000 cells in a row; `[@weight]` after a row was put in above.
- Anything at all as a formula: 10,000 random texts from our own characters, no panic, each under 1 ms.
- 10,000 rows with 5 formulas each: under 200 ms in a release build. Print it.
- The command: the three forms and a mistake.

## Left out

The window (380), sliders (385), charts (390), dates, formulas that fill several cells, colours, Excel files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-table -p strobe-cli`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
