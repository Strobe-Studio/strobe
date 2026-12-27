# Changing, saving and sharing maps from inside a game
<!-- dangle: depends=588 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md` ("Players making their own maps"), `docs/design/publish.md` and `crates/strobe-map/src` (`edit.rs`, `check.rs`).

## Goal

Game code can paint a map with undo, check it against the maker's rules, save it, and turn it into text and back. A game that does not use this carries none of it. The buttons and panels for it are plan 960.

**Not needed for the first game.** No other plan but 960 waits for this one.

Files: `crates/strobe-game/Cargo.toml` (feature `edit`), new `src/map_edit.rs`, `src/host.rs`, `js/strobe.js`, new `tests/map_edit.rs`; `crates/strobe-code/types/strobe.d.ts`, `src/modules.rs` (finding the use); `crates/strobe-publish/src/code.rs`, `src/lib.rs`; `scripts/web.sh`, `scripts/players.sh`, `crates/strobe-web/size.json`; the workflow of 480.

## In code

```ts
const e = this.scene.ground.edit({ tiles: ["grass", "water"], size: [40, 40], must: { start: 1, exit: 1, coin: [1, 20] } });
e.paint(col, row, "water");  e.erase(col, row);  e.fill(col, row, "water");  e.box([0, 0], [3, 3], "grass");
e.raise(col, row, 1);  e.put("start", col, row);  e.take(col, row);  e.resize(24, 16);
e.begin();  e.end();  e.undo();  e.redo();  e.canUndo;  e.canRedo;
e.check();        // [] or [{ says: "The map needs one exit.", at: null }]
e.text();         // as a file     e.line();  // one line to paste, "STROBE1.…"
e.map;            // the map being changed: all of 570 works on it
```

- `tiles`, `size`, `must` become `Limits` (915). The rules are optional; left out: everything in the tile set, 256 by 256, nothing needed. `layers` as well.
- Each call is a `Change` given to `MapEditor::run`. A refusal is an answer, not a mistake in the program: `false`, and `e.problem` has the sentence.
- One `edit` for each shown map; a second call gives the same one. The clips of objects do not run their `update` while a map is edited (`e.done()` lets them go on).
- Edges (935) fit themselves here too.

`map.read(text)`: from a file's text or a line. Gives `{ map, problem }`: exactly one of them is `null`. `map.read(text, rules)` also checks the rules.

`save.map("mine", e)`, `save.maps()` (names with sizes and dates), `save.map("mine")` gives `{ map, problem }` or `null`, `save.removeMap`. They lie among the game's saves (545) under `map/`, up to 1 MB each. A kept map is read with the same care as one from a stranger.

`game.copy(text)` puts text on the clipboard, `game.paste()` gives a promise of text, `game.saveFile(name, text)` and `game.openFile(".json")` let the player choose a file. Browser: only within a press (525 steps at once for that), else the promise fails with a sentence. Programs: `arboard = "3"` (MIT or Apache-2.0, `default-features = false`) and `rfd`. These four are always there, not only with maps. In tests and `strobe play` they use a made-up clipboard: `{ "paste": "…" }` in the script.

## A map from a stranger is only data

Work through this list, one test each:

1. Text over 8 MB is refused before it is read. A line that unpacks to more than 8 MB stops there (915).
2. The size is compared with the rules **before** room is made.
3. A tile's name counts only if the maker's list has it. Otherwise: "This map uses a tile that the game does not have: lava."
4. Objects: only clips named in the maker's rules or already used by the game's own maps; `clip` is looked up in a list and never opened as a path.
5. `set` goes through 060's check; a value that names a file is only taken when the maker's own maps use the same one.
6. `data` arrives as plain values: at most 100 names, 1,000 letters each, one level deep. `__proto__` and `constructor` as names are refused, and objects are made with `Object.create(null)`.
7. `tiles` in the file is ignored: the game's own set is used. The view too.
8. Text in a map is shown as text; `{score}` in it is not filled in, and links do nothing.
9. No panic for 20,000 damaged files (915's way, here through `map.read` in QuickJS), none slower than 50 ms for a small map.

## A player with and one without

- `strobe-game` gets the feature `edit` (= `strobe-map/edit`), `strobe-web` and `strobe-desktop` hand it on. `scripts/web.sh` builds `strobe.js` and `strobe-maps.js`; `scripts/players.sh` also `strobe-player-maps-…`. The part of the library for editing is in `js/maps.js`, beside `strobe.js`, and only goes into those builds.
- Who needs it: `strobe_code::program` gives `uses: BTreeSet<Ability>`; `map-edit` when any packed code has a call `.edit(` or `map.read(` or `save.map` on something from "strobe". When in doubt (`x["edit"]`), it counts. `needs` gets `map-edit`, and publishing takes the other player. **Editor and `strobe play` always have it.**
- The player without it, given such a game: 400's sentence about `needs`.
- `size.json` has numbers for both. The one without must be the same size as before this plan, within 200 bytes.
- The tag: a page may hold both scripts; the first one that can play the game takes it.

## Tests

- `tests/map_edit.rs`: every call, undo of each, limits, `check` with 0, 1 and 2 starts, text and line and back; saved, and read after opening the game anew.
- The nine points above.
- Publishing `first-bounce`: no `map-edit`; the same with one `.edit(` in `logic/`: with it, and it works in the browser test: paint by pressing, `line()`, `map.read`.
- 1,000 strokes on 256 by 256 with drawing: under 8 ms for a step.

## Left out

Buttons and panels (960), sharing over a server, rules for what is fun, code or art from players.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick,edit`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
