# Saved games: slots, versions, and a look inside

<!-- dangle: depends=970 -->

Carries out "Saves" of `docs/design/directed-animation.md`. The simple half, `save.set` and `save.get`, belongs to the 500s and must be there.

**Goal:** a long game keeps several saved games that survive later versions of it, and its maker can look into one, change it and start from it.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/game-code.md` (`save`, "What stays"), the `save` part of `crates/strobe-game/js/strobe.js` and where it stores things on the web, in programs and in the editor.

## In game code

```ts
import { games } from "strobe";

games.now.coins = 3;                                  // plain data of this playthrough
games.save("slot-1", { name: "By the river" });       // with a small picture of the screen
games.list();                                         // [{ slot, name, at, played, picture, version }], newest first
games.load("slot-1");                                 // true, or false when there is none
games.remove("slot-1");

games.version(2, (old) => { old.gold = old.coins; delete old.coins; });   // from 1 to 2
games.start({ coins: 0, level: "scenes/level-1" });   // what a new playthrough begins with
```

- `games.now` is any JSON: numbers, texts, lists, objects. Putting a clip or a function in it is an error that names the place: "games.now.hero is a clip. Keep its place or its name instead."
- The game decides what to do after `load` (usually `this.goto(games.now.level)`). The places of all things on the stage are **not** kept by themselves; the guide says so.
- **Versions:** `games.version(n, change)` is called in `logic/saves.ts` before anything loads. A save with version 1 goes through all later changes in order. A save from a newer game than this one is not opened: `load` gives false, and `games.problem` says why in a sentence.
- **By itself:** `games.auto()` writes the slot `auto`, at most once every 5 seconds. `games.autoOnLeave = true` also when the page is hidden or the program closes.
- **Never half a save:** write the new one under another name, read it back, then swap. The one before stays as `<slot>.old` and is used when the newest cannot be read.
- Storage: through what `save` uses, under `games/<slot>`. The picture is 320 wide, JPEG or PNG, whatever the player can make without a new crate, at most 40 KB. When the browser refuses (full, or private window), `save` gives false and `games.problem` says so; the game goes on.

Files: `crates/strobe-game/js/strobe.js` (or a file beside it that is packed only when used, if the 500s have such a way), its types, `crates/strobe-game/tests/`.

## In the editor

A page **Saved games**, opened from the Play tab's dots menu and with `strobe saves <project>`: the games saved by playing in the editor, as rows with picture, name, time, version. One opened shows `games.now` as a tree with fields to change.

- **Play from here** starts the game with this one loaded.
- **Keep as test start** writes it to `tests/saves/<name>.json`. A play script may then say `"save": "tests/saves/before-the-boss.json"`, and so may the automatic player (990).
- **Try with the new version** loads every file in `tests/saves/` with today's `logic/saves.ts` and shows which fail. `strobe check` does the same when a type check runs.
- Remove one, remove all.

Saves of the editor lie in the user's data folder under the project's game id, not in the project.

Files: `crates/strobe-core/src/saves.rs`, `crates/strobe-cli/src/main.rs`, `src/saves.tsx`, `Saves.test.tsx`.

## The guide

In the template's skill for game code: a part "Saves" with `logic/saves.ts` as an example, and three rules: keep what decides, not what is drawn; add a version whenever a name in `games.now` changes; keep one test start for each version that people have.

## Tests

1. Save, load, list, remove, in QuickJS and, if the 500s test there, in a browser.
2. From version 1 to 3 through two changes; a save from version 4 is refused with the sentence.
3. Broken bytes in the newest: the one before is loaded.
4. A full store: false, and the game runs on.
5. A clip in `games.now`: the error names the place.
6. The page: play the example, save, change a number, Play from here, see it. Pictures at both sizes with `scripts/hidden.sh`.

## Left out

Saves on a server or shared between computers, hiding saves from cheating, keeping the whole stage.

Done when: `scripts/test.sh`
