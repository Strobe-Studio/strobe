# Saved values, and tables with formulas in code
<!-- dangle: depends=540 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/sound-and-tables.md` (Tables), plans 545 and 370 (perhaps in `done/`).

## Goal

`save` works in the Play tab, in tests, in browsers and in programs. `table` (545) works out formulas (370) and named values (385).

Files: `crates/strobe-game/src/tables.rs`, `src/host.rs`, `js/strobe.js`, `tests/values.rs`; `crates/strobe-code/src/types.rs`, `types/strobe.d.ts`; `crates/strobe-web/js/game.js`; `crates/strobe-desktop/src/lib.rs`, new `src/keep.rs`; `ext/strobe-native/src/game.rs`, `src/play.tsx`; the template's `game-code` skill.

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

`save.set(name, value)`, `save.get(name, otherwise)`, `save.remove(name)`, `save.names()`.

- Any JSON up to 1 MB for each name, 5 MB together. Functions, clips and `NaN` are errors that name the place: "progress.hero is a clip. Save what you need of it, such as its x and y."
- `get` gives a copy; changing it saves nothing.
- `set` gives `true`, or `false` when it could not be kept (private window, full disk). The game goes on.
- `host.keep(name, text | null)` and `host.kept(name)` are the only way out. Plan 980 (saved games) uses them too.
- **Browser:** `localStorage`, key `strobe:<id>:<name>`. Not asked before the first use; on failure the values live as long as the page.
- **Programs:** one file for each name in the user's data folder: `~/.local/share/<id>/` (`XDG_DATA_HOME`), `~/Library/Application Support/<id>/`, `%APPDATA%\<id>\`. File name: the name in letters, digits and dashes, everything else as `%XX`. Written beside and renamed, the one before kept as `.old` and read when the newest is broken. `strobe-player --data <folder>` for tests.
- **Play tab:** `.strobe/play/saves/`, with `play/` in `.strobe/.gitignore`, so trying a game never touches a player's own. The dots menu in the tab's row gets **Forget saved values**.
- **Tests:** memory.
- The names of two games never meet, since `id` is in the key. No `id` in the pack: the slug of its name.

## Tests

- Tables: named values, a formula, a failed one. A wrong column name is a type error (530's way of testing). `mix` and the ten numbers in the browser.
- Saves: set, get after opening the game anew, too large, a clip inside, a broken newest file, names with `/` and `..` and umlauts stay in the folder.
- Browser: `localStorage` that throws; from `file://`.
- Play tab: saved, ended, started: still there; forgotten.
- Programs: `--data` in a temporary folder. **No test writes into the real data folder.**

## Left out

Slots, versions and pictures of saved games (980), saving on a server, changing tables while playing, reading files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
