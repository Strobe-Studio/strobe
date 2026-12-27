# Chance that can be repeated, and tables of numbers in code
<!-- dangle: depends=565 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md` (Tables).

## Goal

`random` and `table` of `game-code.md` work in the Play tab and in `strobe play`: a list of guns lies in `data/guns.csv`, and code reads it. Tables of plain values only. Formulas come with 370, named values and saving with 547, and nothing here has to change for them.

Files: new crate `crates/strobe-table` (`Cargo.toml`, `LICENSE`, `src/lib.rs`, `src/csv.rs`, `tests/csv.rs`); `crates/strobe-game/Cargo.toml`, new `src/tables.rs`, `src/host.rs`, `js/strobe.js`, new `tests/values.rs`; `crates/strobe-code/src/play.rs` (`seed`); `AGENTS.md` (one row, and the licence rule); the template's `game-code` skill.

## Chance

- `random()` from 0 up to 1, `random.whole(from, to)` with both ends, `random.pick(list)`, `random.chance(0.3)`, `random.mix(list)` (a new list), `random.seed` to read and set.
- One generator, in `strobe.js` and not in Rust, with whole numbers of 32 bits (`Math.imul`), so it costs no call. Use `sfc32`, seeded through `splitmix32`; both are a few lines and in the public domain. The first ten numbers for seed 1 are written into a test. If something in Rust needs chance, it asks for its own (`vary`, 536).
- The seed: from the clock in a real game, 1 in tests and `strobe play` unless given.
- `gameMath`, which 510 puts in the place of `Math`: an object with all of `Math` and `random`.
- A play script has `"seed": 7`, and `strobe play` has `--seed`, which wins.

## strobe-table: csv.rs

**Apache-2.0**, no dependencies, no files: a text in, cells out. It must not depend on `strobe-core`. Maps read their tile sets with it (910), and 370 builds its formulas on it, so it has 370's form from the start:

```rust
pub enum Value { Empty, Number(f64), Text(Arc<str>), Yes(bool) }
pub struct Table { /* rows */ }
impl Table {
    pub fn read(text: &str) -> Table;                              // never an error: every text is a table
    pub fn rows(&self) -> usize;  pub fn columns(&self) -> usize;
    pub fn raw(&self, row: usize, column: usize) -> &str;          // row 0 has the names
    pub fn plain(&self, row: usize, column: usize) -> Value;       // what the text is
}
```

- RFC 4180: commas, or tabs, or semicolons when the first line has more of those than commas; quotes, doubled quotes, line breaks in quotes; a byte mark at the start; `\r\n` or `\n`; rows of unequal length.
- The first row has the column names. A name used twice counts for the first one.
- A cell is a **number** when all of it is one: `12`, `-0.5`, `1e3`. Not: `007`, `1,5`, `+4`, `1_000`, spaces around it, `NaN`. Else `true` or `false` in any case, empty, or text.

## In code

`table("guns")` for `data/guns.csv`, `table("levels/waves")` for one elsewhere.

```ts
const guns = table("guns");
guns.rows                        // all, as objects with the columns' names
guns.get("rifle")                // by the first column; undefined when it is not there
guns.find((r) => r.price < 10)   // also: filter, length, for (const r of guns)
```

- A cell is a number, `true` or `false`, or text; empty is `null`. A **column** has one type: when one cell in it is text, all are text, so that `"007"` stays.
- Rows are frozen: "A table does not change while playing. Copy the row: { ...row }."
- Read once through `Files` (add `fn text(&mut self, path: &str) -> Result<String, String>`; `Live` gives it with `Project::read`) and kept; rows are made as JavaScript objects once, so a row for each step is cheap.
- `data("story")` for `data/story.json` gives a frozen object.
- Errors: "There is no table itms in data/. Did you mean items?" A cell that begins with `=` gives `NaN` and one console line: "data/guns.csv C3 has a formula. Those are not worked out yet."

## Tests

- csv: quotes, line breaks in cells, `\r\n`, no last line end, a byte mark, semicolons, uneven rows, an empty file; 10,000 random texts, no panic.
- The ten numbers; `whole` over 100,000 tries is even within 2 %; `mix` keeps everything; the same seed twice gives the same game, another seed another.
- Tables: types of columns, `"007"`, empty cells, a missing row, a frozen row, a wrong table name, a formula, 10,000 rows read in under 50 ms in a release build.
- `cargo tree -p strobe-table` shows nothing but itself.

## Left out

Formulas (370), named values, `with`, saving, types, browsers and programs (547), changing tables while playing, a page for tables (380).

## When you are done

- Quick check while working: `cargo test -q -p strobe-table && cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
