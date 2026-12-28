# Saved values in browsers and programs, and tables with formulas in code
<!-- dangle: depends=540,547 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md` (Tables), plans 545 and 370 (perhaps in `done/`).

## Goal

`save` works in the Play tab and in tests since 547. Here it comes to browsers and programs. `table` (545) works out formulas (370) and named values (385).

Files: `crates/strobe-game/src/tables.rs`, `src/host.rs`, `js/strobe.js`, `tests/values.rs`; `crates/strobe-code/src/types.rs`, `types/strobe.d.ts`; `crates/strobe-web/js/game.js`; `crates/strobe-desktop/src/lib.rs`, new `src/keep.rs`; the template's `game-code` skill.

## Tables

```ts
items.with({ LEVEL: 10 })        // the same table worked out with other named values
values.LEVEL = 5                 // the project's named values, for tables and for text
```

- A cell is what `strobe-table` says it is. Formulas give what they give; one that failed gives `NaN` and one console line with the cell.
- After `values.LEVEL` changed, a table that uses it is worked out anew when asked next. Rows held from before stay as they were. `values` changes `Library.names` too, so that `{LEVEL}` in a text follows.
- **Types:** `project.d.ts` gets `interface Tables { "items": { name: string; weight: number; … } }`, with `| null` for columns that have empty cells, and `Values`. Columns whose names are no plain word are reached as `r["max speed"]`.
- Publishing packs only tables named in plain text in `table("…")`, and all of `data/` when a name is worked out by code (510's parser tells which).
- `strobe check` notes `Date.now()` once for each file: "Date changes from run to run. For game rules use game.time."
- `random` and `table` in browsers and programs give the same as in the Play tab.

## Saving

The calls, their limits and errors are those of 547. Only the place where values are kept is new; it goes through the same two functions of `Files` or, in a browser, their like.
- **Browser:** `localStorage`, key `strobe:<id>:<name>`. Not asked before the first use; on failure the values live as long as the page.
- **Programs:** one file for each name in the user's data folder: `~/.local/share/<id>/` (`XDG_DATA_HOME`), `~/Library/Application Support/<id>/`, `%APPDATA%\<id>\`. File name: the name in letters, digits and dashes, everything else as `%XX`. Written beside and renamed, the one before kept as `.old` and read when the newest is broken. `strobe-player --data <folder>` for tests.
- The names of two games never meet, since `id` is in the key. No `id` in the pack: the slug of its name.

## Tests

- Tables: named values, a formula, a failed one. A wrong column name is a type error (530's way of testing). `mix` and the ten numbers in the browser.
- Browser: `localStorage` that throws; from `file://`.
- Programs: `--data` in a temporary folder; a broken newest file; names with `/`, `..` and umlauts stay in the folder. **No test writes into the real data folder.**

## Left out

Slots, versions and pictures of saved games (980), saving on a server, changing tables while playing, reading files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
