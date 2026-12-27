# A map editor inside a finished game

<!-- dangle: depends=950 -->

Carries out "Players making their own maps" of `docs/design/maps.md`. **A wish, not a need: no other plan may wait for this one, and the first game goes ahead without it.** It also needs the game code calls for maps from the 500s and publishing from the 400s: before you begin, look whether `m.edit(` works in a scene's code and whether `strobe publish` exists. If not, stop and report that; do not build them here.

**Goal:** a maker drops one clip from the library into a scene, and players of the game can build, test, save and share their own maps.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `docs/design/game-code.md` (Maps, Buttons, the rest of "strobe"), `docs/design/library.md` (settings, pins), `docs/design/publish.md` (the second build with `map-edit`).

## What it is

A set of ordinary clips with ordinary code, written with nothing but what every game has. **No Rust in this plan.** If something is missing in the calls, write down what, and choose the simplest way around it.

## Files

| File | What |
|---|---|
| `crates/strobe-core/sets/map-editor/library/` | the clips and their code, see below |
| `crates/strobe-core/src/sets.rs` | puts a set into a project: `add(project, "map-editor")` |
| `crates/strobe-cli/src/main.rs` | `strobe add map-editor` |
| `src/library.tsx` | in the Library's Add menu: Ready-made, Map editor |
| `examples/map-maker/` | a tiny game that uses it, and its test script |
| the template's `maps` skill | how to use and restyle it |

`add` copies the files into `library/Map editor/` and never overwrites: when a file is there and different, it says so and leaves it. After that they belong to the maker.

## The clips

| Clip | What |
|---|---|
| `MapEditor.clip.json` and `.ts` | all of it, 1280 by 720, with pins so that it fits other sizes |
| `ToolButton` | a button with the settings `icon`, `label`, `chosen` |
| `TileButton` | shows a tile, with its name |
| `TileList` | rows of `TileButton` that can be scrolled by wheel and by finger |
| `SmallButton` | with `label`: Undo, Redo, Test, Save, Share, Leave |
| `Question` | a sentence and two buttons |

Look: dark rounded plates at the left (tools) and the bottom (tiles), the map in all the room behind them; at least 44 units for everything one touches. One setting each for the plate's color and the accent color on `MapEditor`, passed on to all, so that restyling takes a minute.

The settings of `MapEditor` are what the maker decides:

| Setting | Meaning | Left out |
|---|---|---|
| `map` | the map to start from | an empty one |
| `tiles` | which tiles players may use, with spaces between | all |
| `largest` | columns and rows, `40x40` | 64x64 |
| `must` | `start:1 exit:1 coin:1-20` | nothing |
| `play` | the scene that plays a map | no Test button |
| `slots` | how many maps can be kept | 12 |

They are handed to `m.edit({ tiles, size, must })`.

## Using it

- **Tools:** pencil, box, fill, eraser, hand; ground up and down only if the map uses heights. A drag paints; two fingers, or the hand, or the right button, move; the wheel and a pinch zoom. A gamepad or the arrow keys move a cursor from tile to tile, and A or Enter paints.
- A small line at the top says what is still missing, from `m.check()`: "Needs an exit." Test and Share are off until it is empty.
- **Test** goes to the scene in `play` with `{ map, back: true }`, and Escape or Start comes back to the same place with the same undo steps.
- **Save** keeps it with `save.map` under a name; **My maps** shows the slots with a small picture, name and size, and Open, Copy, Delete (asks once).
- It saves by itself, as "Unsaved map", every 20 seconds and on leaving.
- **Share:** a line of text is put on the clipboard when it is under 8,000 letters; otherwise a file is saved. **Open a shared map:** paste or choose a file. A bad one shows the sentence that `map.read` gives, and nothing else happens.

If `strobe` has no call yet for the clipboard or for choosing a file, leave out that half and say so; do not reach around it to the browser.

## The example

`examples/map-maker`: a title with Play and Make a map; a level scene that takes a map and lets a small figure walk with `m.path` and `hero.walk` to the exit; the editor. Use the tile set of `examples/first-bounce`.

## Tests

1. A play script (`strobe play`): open the editor, choose water, paint three tiles, undo one, save, leave, open again: two are there.
2. A map without an exit cannot be tested; with one it can, and the figure arrives.
3. Shared lines: a good one; one with a tile that is not allowed; a cut one; one of 5 MB of rubbish. Three clear sentences, no crash, under a second each.
4. Published as a web page: `needs` has `map-edit`. `examples/first-bounce` published: it has not, and its player has not grown.
5. Pictures at 1280 by 720, 1920 by 1080 and 800 by 1280 (a phone held upright). Look at them.
6. `strobe add map-editor` twice: the second time nothing changes, and it says so.

## Left out

Putting maps on a server, playing them together, votes, code or new tiles made by players.

Done when: `scripts/test.sh`
