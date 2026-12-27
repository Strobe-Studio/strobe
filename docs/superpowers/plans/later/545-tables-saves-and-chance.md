# Tables, saved values and repeatable chance
<!-- dangle: depends=540 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md` (Tables).

Tables with formulas come from `crates/strobe-table` (plan 370), named values from its `names.rs` (385). The rules for what is a number, a yes or a text are those of 370.

## Goal

`table`, `save` and `random` of `game-code.md` work the same in browsers, programs and tests.

Files: `crates/strobe-game/Cargo.toml`, new `src/tables.rs`, `src/host.rs`, `js/strobe.js`, new `tests/values.rs`; `crates/strobe-code/src/types.rs`, `types/strobe.d.ts`; `crates/strobe-web/js/game.js`; `crates/strobe-desktop/src/lib.rs`, new `src/keep.rs`; the template's `game-code` skill.

## Chance

- `random()` from 0 up to 1, `random.whole(from, to)` with both ends, `random.pick(list)`, `random.chance(0.3)`, `random.mix(list)` (a new list), `random.seed` to read and set.
- One generator, in `strobe.js` and not in Rust, with whole numbers of 32 bits (`Math.imul`), so it costs no call. Use `sfc32`, seeded through `splitmix32`; both are a few lines and in the public domain. The first ten numbers for seed 1 are written into a test. If something in Rust needs chance, it asks for its own (`vary`, 535).
- The seed: from the clock in a real game, 1 in tests and `strobe play` unless given.
- `gameMath`, which 510 puts in the place of `Math`: an object with all of `Math` and `random`.
- `Date.now()` is left alone, but `strobe check` notes it: "Date changes from run to run. For game rules use game.time." (Once for each file.)

## Tables

`table("items")` for `data/items.csv`, `table("levels/waves")` for one elsewhere.

```ts
const items = table("items");
items.rows                       // all, as objects with the columns' names
items.get("sword")               // by the first column; undefined when it is not there
items.find((r) => r.price < 10)  // also: filter, length, for (const r of items)
items.with({ LEVEL: 10 })        // the same table worked out with other named values
values.LEVEL = 5                 // the project's named values, for tables and for text
```

- A cell is what `strobe-table` says it is: a number, `true` or `false`, text (`007` too); empty is `null`. A **column** has one type: when one cell in it is text, all are text, so that `"007"` stays. Formulas give what they give.
- Rows are frozen: "A table does not change while playing. Copy the row: { ...row }."
- Read once and kept. After `values.LEVEL` changed, a table that uses it is worked out anew when asked next. Rows held from before stay as they were.
- `values` changes `Library.names` too, so that `{LEVEL}` in a text follows.
- A row for each step is cheap: rows are made as JavaScript objects once.
- `.json` in `data/`: `data("story")` gives a frozen object.
- Errors: "There is no table itms in data/. Did you mean items?"; a formula that failed gives `NaN` and one console line with the cell.
- **Types:** `project.d.ts` gets `interface Tables { "items": { name: string; weight: number; … } }`, with `| null` for columns that have empty cells, and `Values`. Columns whose names are no plain word are reached as `r["max speed"]`.
- Publishing packs only tables named in plain text in `table("…")`, and all of `data/` when a name is worked out by code (510's parser tells which).

## Saving

`save.set(name, value)`, `save.get(name, otherwise)`, `save.remove(name)`, `save.names()`.

- Any JSON up to 1 MB for each name, 5 MB together. Functions, clips and `NaN` are errors that name the place: "progress.hero is a clip. Save what you need of it, such as its x and y."
- `get` gives a copy; changing it saves nothing.
- `set` gives `true`, or `false` when it could not be kept (private window, full disk). The game goes on.
- `host.keep(name, text | null)` and `host.kept(name)` are the only way out. Plan 980 (saved games) uses them too.
- **Browser:** `localStorage`, key `strobe:<id>:<name>`. Not asked before the first use; on failure the values live as long as the page.
- **Programs:** one file for each name in the user's data folder: `~/.local/share/<id>/` (`XDG_DATA_HOME`), `~/Library/Application Support/<id>/`, `%APPDATA%\<id>\`. File name: the name in letters, digits and dashes, everything else as `%XX`. Written beside and renamed, the one before kept as `.old` and read when the newest is broken. `strobe-player --data <folder>` for tests.
- **Editor and tests:** 550 and 565 give their own drawer. Until then: memory.
- The names of two games never meet, since `id` is in the key. No `id` in the pack: the slug of its name.

## Tests

- The ten numbers; `whole` over 100,000 tries is even within 2 %; `mix` keeps everything; the same in QuickJS and the browser.
- Tables: types of columns, `"007"`, empty cells, a missing row, a frozen row, named values, a formula, 10,000 rows read in under 50 ms.
- A wrong column name is a type error (530's way of testing).
- Saves: set, get after opening the game anew, too large, a clip inside, a broken newest file, names with `/` and `..` and umlauts stay in the folder.
- Browser: `localStorage` that throws; from `file://`.
- Programs: `--data` in a temporary folder. **No test writes into the real data folder.**

## Left out

Slots, versions and pictures of saved games (980), saving on a server, changing tables while playing, reading files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
