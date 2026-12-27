# Old levels become map files
<!-- dangle: depends=586,574,950 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, `crates/strobe-map/src` and the template's `maps` skill.

## Goal

Levels kept in the old game's code or data become `levels/<name>.map.json` with a tile set, by a short recipe that an agent writes and corrects until the picture is right. Then the map editor opens them.

Files: new `crates/strobe-cli/src/old_map.rs`; `src/main.rs`, `tools.rs` (tool `import_map`); new `crates/strobe-cli/tests/old_map.rs`; a part "Bringing in old levels" in the template's `maps` skill.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Finding them

`strobe import-map <project> --find` looks through `references/flash/` and lists what looks like a level, with its place, size and which numbers are in it:

```
1  classes/game/Maps.as:31      <map> 1 of 5      ground 12 by 9, numbers 1 2 5   7 things with cx, cy
2  data/world.txt               rows of text, 40 by 60, letters . # T ~
3  classes/World.as:12          array myMap1, 24 rows of 32, numbers 0 to 37
4  scenes/main.as:1888          map = [[…]] 1 of 12, in function makeLevel by case; beside it: starts, goal, items
```

The forms, all with one small reader each:

- **XML written in ActionScript 3 code,** one after another in a class (`m = <map>…</map>;`): cut it out by counting tags, not by searching for the end. `{Weapon.RIFLE}` in it is code: look the constant up in `numbers.csv` or the class (586); not found: keep the words and list them.
- XML and JSON files; Tiled's `.tmx` and `.tmj` (layers as `csv` or `base64` with zlib, `firstgid`).
- **Rows inside one text:** cells divided by commas, rows by line ends **or a letter** (`1,1,2X1,2,2`). Guess it from what is left when numbers and commas are taken out.
- Arrays `[[1,1,0],[…]]`, `new Array(…)`, one flat array with a width.
- **ActionScript 1 and 2: levels set one after another inside a function,** the same names in each piece:

  ```as
  case 3 :
      map = [
      [1,1,4,4],
      [1,2,2,4]];
      starts = [[0,3],[1,0]
      ];
      game.goal = [2,1];
      break;
  ```

  The pieces are the `case`s of one `switch`, or `if (level == 3) { … }` one after another. A piece is one level; its number is the one in the `case`; every list or plain value set in it is one of its fields (`map`, `starts`, `game.goal`). Two `switch`es in one function (missions and trainings, say) are two groups with numbers of their own: `--find` lists them apart. What stands before the first piece holds for all. A `case` with nothing but a call (`makeRandom()`) is listed as "made by code".
- **What such lists look like in truth:** rows over many lines, comments between them, a semicolon missing, a comma too many, `var name:Array =` with a type, a name (`GRASS`) or `random(2)` in place of a number. A name with a fixed value in the same file is looked up; anything else stays as text and is listed, never worked out.
- **What the tiles mean,** when it is written one after another (`t4.prototype.walk = true; t4.prototype.h = 20;`): `--find` shows it, 589 makes a table of it, and the recipe takes columns from there: `"about": "references/flash/tables/tiles.csv"` with the old number in `old`.
- CSV and plain rows of letters.

These readers are for data, not for ActionScript: nested brackets, numbers, words, comments, and `case` or `if` as borders. Nothing else. They live in one module that 589 uses too.

## The recipe

`references/flash/levels/campaign.recipe.json`, one for all levels of the same form:

```json
{ "from": "classes/game/Maps.as", "each": "map", "to": "levels/{name}.map.json", "name": "name",
  "view": { "kind": "iso", "size": [64, 32], "up": 16 },
  "tiles": "levels/old.tiles.csv",
  "ground": { "take": "ground/rows", "row": "auto", "cell": ",", "order": "rows",
              "frames": "library/tiles/Tile.clip.json", "first": 1,
              "tile": { "1": { "name": "grass", "walk": true }, "2": { "name": "wall", "walk": false, "high": 2 } } },
  "objects": [ { "take": "things/thing", "col": "cx", "row": "cy",
                 "clip": { "from": "look", "is": { "art::Guard": "library/units/Guard.clip.json" } },
                 "set": { "health": "stats@health" }, "data": { "team": "team" } } ],
  "data": { "goal": "goal" } }
```

- Paths go through elements with `/`, attributes with `@`; for arrays `[0]`.
- For levels set in a function: `"each": { "in": "makeLevel", "group": 2 }`, and paths are the names in the piece: `"take": "map"`; for `starts = [[0,3],…]` an object with `"take": "starts", "col": 0, "row": 1, "set": { "side": "=player" }` (`=` gives the text itself); a single place such as `goal = [2,1]` is a list with one entry. Two lists for two sides are two entries.
- `"names"`: a list in the scripts that has the levels' names in the same order, else `mission-03`.
- **`frames`:** very often all tiles are the frames of one clip, and the code shows frame number + 1 (`"first": 1`). Each number that is used becomes a tile. A tile set can show only whole clips, so each gets a small clip, `library/tiles/tile-07.clip.json`, with the names from `tile` or the clip's labels. It holds **one instance** of the old clip, with the look set (`"set": { "look": "grass" }`) when 578 made a choice of it, else with `play: "hold"` and `first`. The drawing stays in the one old clip.
- **Mirrored tiles:** what is mirrored inside a frame stays so by itself. When the old code mirrors a tile (`scaleX = -1`, a number that means "the same, turned around"), write `"mirror": true` at that number in `tile`: its small clip holds the instance with `flip`. The skill says to look for this. It has nothing to do with `flip` of the view.
- **The view** comes from the old sums. The skill shows how to read them: `x = (col - row) * T; y = (col + row) * T / 2` is `iso` with tiles of `2T` by `T`; `x = col * T` is `square`; `(row - col)` is `iso` with `"flip": true`.
- `order: "columns"` for `map[x][y]`: the most frequent mistake. Without it the tool guesses from the sizes and says so.
- `--guess` writes a first recipe with every number found in it.
- Numbers, things or paths without an entry are listed all at once, with how often and where first. They do not stop the rest: the cell gets the tile `old-37`.

`strobe import-map <recipe>` writes maps and tile set. What is in a tile set already stays. Maps somebody changed since: only with `--again`. `--picture <file>` draws each result.

**What does not fit** (stories and rules in the same XML): `"rest": "references/flash/levels/{name}.json"` writes the whole level as JSON, so nothing is lost and an agent can turn it into tables.

## Tests

- Each form of `--find` with a small made-up sample, among them two levels in one class, with a constant in curly brackets.
- ActionScript 2: a function with two `switch`es of 3 levels each and one `if` chain, a list with a comment, a comma too many, a missing semicolon, a `random(2)`; two lists of starting places; tile properties by `prototype`. **Nothing is lost:** the number of cells and places in the maps equals the number counted straight from the text of the script.
- Rows of unequal length, and a starting place outside the map or on a tile one cannot walk on: written, and said in the notes, since old levels do have such mistakes.
- Rows divided by a letter and by line ends. Columns first. Flip.
- Tiles from the frames of one clip, with and without a choice; an unknown number; a mirrored tile beside its unmirrored one, looked at as a picture.
- Objects with settings: `strobe check` is quiet, and `m.objects("Guard")` finds them (`strobe play`).
- Tiled, with base64 and zlib.
- A tile set that is there is added to.
- One recipe from start to end, with a picture. Look at it.
- Nested 100,000 deep, XML with entities, a map of 50,000 by 50,000: refused, no panic.

## Left out

Knowing by itself what a number means; levels placed by hand on a timeline (they stay scenes); levels made by chance in code; the old game's own level editor.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test old_map`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
