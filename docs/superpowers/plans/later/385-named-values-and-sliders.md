# Named values, and trying numbers with sliders
<!-- dangle: depends=380 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Named values such as `LEVEL` live in one table, every formula and text can use them, and sliders try them out without changing the file. It carries out "Named values" and "Try the numbers" in `docs/design/sound-and-tables.md`.

Files: new `crates/strobe-table/src/names.rs`; `crates/strobe-core/src/tables.rs`, `project.rs`, `check.rs`; `crates/strobe-player/src/art.rs` (only if `Library.names` needs it); `ext/strobe-native/src/lib.rs`; `src/studio.ts`, `src/table.tsx`, new `src/numbers.tsx`, new `Names.test.tsx`.

## The table of names

`data/names.csv`, an ordinary table:

```csv
name,value,min,max,step,note
LEVEL,1,1,50,1,The player's level
CRIT,0.15,0,1,0.05,Chance of a hard hit
BOSS_HP,=enemies!health*3,,,,
```

- `name` and `value` must be there; the other columns may be missing or empty, in any order. More columns are kept and ignored.
- A name starts with a letter and has letters, digits and `_`. Not one that looks like a cell (`LV2`, `A1`), a function's name, `TRUE` or `FALSE`.
- A value may be a formula and use other names; loops are found by the `Book`. Only numbers, and yes and no as 1 and 0.
- Without `min` and `max` the slider goes from 0 to twice the value, for 0 to 100, for a value under 0 from twice the value to 0. Without `step`: whole numbers when the value is whole and the range over 10, else a hundredth of the range.

```rust
pub struct Named { pub name: String, pub raw: String, pub min: Option<f64>, pub max: Option<f64>, pub step: Option<f64>, pub note: String, pub row: usize }
pub fn read(table: &Table) -> (Vec<Named>, Vec<(usize, String)> /* row, what is wrong */)
```

The `Book` uses it for every formula; the simple reading in the command of 370 goes away in favour of this.

## In texts

`Library.names` (made in 210, empty until now) is filled in `project::library` from this table, worked out with all the tables it needs. So `{LEVEL}` and `{BOSS_HP:,}` show in scenes, videos and clips. A changed table is noticed by its stamp like art, and the stage follows. A clip's or a scene's setting with the same name wins.

`strobe check`: a wrong name or value ("data/names.csv row 3: LV2 looks like a cell. Call it LEVEL_2."), a name twice, a formula that uses an unknown name, and a hint for a name that is written in a formula or a text but differs in letters only.

## Trying numbers

The `Book` gets `pub fn try_names(&mut self, tries: BTreeMap<String, f64>)`: they win over the table until taken away. They are in memory only and belong to the window, not to one file: LEVEL 10 in one table is LEVEL 10 in the table beside it. They are **never** used by texts on the stage, by rendering, by `strobe table` (which has `--set`), or when saving results.

`Studio.names()`: `[{ name, value, tried, min, max, step, note, formula }]`. `Studio.tryName(name, value | null)`. `Studio.keepNames()` writes the tried values into `data/names.csv` as one undo step of that table, also when it is not open. A name whose value is a formula can be tried, but Keep leaves it out and says "BOSS_HP is worked out, so it was not kept."

## The right panel: src/numbers.tsx

For a table in front, the section **Try the numbers**, as in the mockup:

- One line for each name that this table uses, directly or through other tables (`needs` of 370), in the order of the names' table. Label in `text-sm`, a slider (nsh's `Slider`), the value at the right as a scrub number that can also be typed.
- While a value is only tried, it is yellow, and a small round arrow after it takes it back. Under the lines then stand two buttons: **Keep** and **Put back**.
- Pointing at the label shows the note.
- The table changes while the slider moves: at least 30 times a second with 10,000 rows of which 100 are seen. Only the seen cells are asked for again.
- When cells changed through a try, they are shown in yellow **bold**, and the top of the page has a thin yellow line with the words "Trying LEVEL 10".
- In grey at the end: **All named values** opens `data/names.csv`; when there is none, **Name a value** asks for name and value in place and makes the file.
- Tries stay while the window is open. Closing the project ends them.

In a cell with a plain number, right click: **Name this value**. It asks for a name, puts the number in the names' table and writes `=NAME` in the cell, one undo step in each file.

## Tests

- `names.rs`: the example; missing columns; each wrong name; a loop between two names; `BOSS_HP` through another table.
- Precedence of tries, and that rendering, `to_values` and texts do not see them.
- `Library.names`: a scene with `{LEVEL}` in a render shows 1; after the file says 7, 7.
- Keep: one undo step; the rows of the other names are the same bytes.
- Window (`Names.test.tsx`): items and names made by the test; drag the slider, picture in the middle with yellow numbers; Put back; again and Keep, the file has the value; Name this value; undo.
- Print how long one step of the slider takes with 10,000 rows, in a release build.

## The guide for agents

In "Tables" of the `project-layout` skill: the example, "a number used in more than one place gets a name", and `strobe table data/items.csv --set LEVEL=10`.

## Left out

A chart of it (390), several sets of values to compare, names that hold text, names that belong to one table only.

## When you are done

- Quick check while working: `cargo test -q -p strobe-table -p strobe-core` and `scripts/hidden.sh nsh test --target linux Names.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
