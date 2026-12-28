# A map opens as a map, to look at
<!-- dangle: depends=920 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/window.md`, `docs/design/command-line.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/`, `crates/strobe-player/src/map.rs`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Opening a `.map.yaml` shows the map, square or isometric, and not its text. One can move over it, switch layers and overlays on, see who starts where, and point at a cell to read what is there. Nothing is changed here; 930 turns this same page into the editor.

Files: new `crates/strobe-core/src/maps/look.rs` (or beside `maps.rs`), new `crates/strobe-map/src/overlay.rs`; `ext/strobe-native/src/map.rs` (new), `lib.rs`; new `src/map.ts`, `src/map.tsx`; `src/pages.tsx`; `crates/strobe-cli/src/tools.rs` (`map picture`); `docs/design/window.md`; new `Map.test.tsx`; the template's `maps` skill.

## The page

- The view `strobe/map` draws with the player's map painter, so it looks as in the game. It opens with the whole map in view. Dragging with the middle button or with Space held moves it, the wheel zooms at the pointer, `1` shows it at its own size, `0` all of it: as on the stage.
- **Map** and **Text** buttons at the upper right, as a CSV has Table and Text. Text is where it is changed until 930. A map with a mistake opens as text, with the mistake and its line above it.
- **It follows the file:** a change from outside is shown within a second, without moving the view.
- At the bottom, where a scene has its timeline: **Layers**, front one on top, each with an eye. The eyes here are only for looking and are not saved. Below the tile layers stand **Objects** and **Heights** (off at first).
- **The footer:** size and view; and for the cell under the pointer its column and row, height, the tile of each layer, and its objects.

## Overlays

A button **Show** over the map opens a list. One overlay at a time.

- **Any column of the tile set that is not about its picture**, in the order of the table: `walk`, `see`, `cost`, `cover`, whatever this game has. Nothing is built in by name.
- Yes and no: cells with *no* get red at 35%; the others nothing. Numbers: from clear to yellow at 60%, lowest to highest in this map, with the number on the cell when a tile is at least 28 points wide. Words: one of eight colours for each word, with a small list of what they mean; more than eight share the last one.
- The value of a cell is that of the top tile which has one in that column. A wide tile counts on every cell it covers. It is the same rule as `m.is` in game code (570): write it once, in `overlay.rs`, without a window.
- **From here:** a press on a cell shows in green where one can walk from it, by `reach` (912), and says how many cells. Escape ends it.

```rust
pub enum Overlay { Column(String), Heights, From([i32; 2]) }
pub enum Seen { No, Share(f32, String), Word(usize) }
pub fn overlay(map: &Map, tiles: &TileSet, what: &Overlay) -> Vec<([i32; 2], Seen)>;
```

They are drawn as marks (920): on the top of the cell, under what stands on it.

## What has no picture

Nothing on a map is invisible here, and a missing picture never makes a hole.

- **A tile without `show`**, or whose file is missing: a flat cell in a colour made from its name, with the name's first letters. With `high` it is a plain box of that height.
- **An object with a `clip`:** the clip, standing on its first frame, with its `set`.
- **An object without one** (a place, 910): what its kind looks like, at 60%, with its name below. That is read from `levels/kinds.yaml`:

```yaml
strobe: 1
kinds:
  start-player:
    stand_in: {clip: library/Soldier.clip.yaml, set: {look: up-right}}
    color: "#3b82f6"
```

  Only `stand_in` and `color` are read here; 942 adds the rest. Unknown names in this file are left alone until then, not errors. Without a kind, or without `stand_in`: a flag on the cell in the kind's colour, else one made from its name. **Stand-ins are for the editor only. A game never draws them.**
- Two places on one cell lie side by side, a little smaller.

These drawings are made in `look.rs` and handed to the painter from outside, as `Placed` and `Mark` are. The painter of a finished game does not learn about kinds.

## The command

`strobe map picture <map> [--out a.png] [--area 10,4,20,12] [--show walk] [--hide roofs] [--no-objects] [--size 1200]` draws the same picture, with the numbers of columns and rows small along the edges, so that an agent can say where something is wrong. Entry in `TOOLS`, over MCP too. 950 adds the other `strobe map` commands.

## The example

`first-bounce` has a map since 910. Give it two places of a kind with a stand-in, and one tile without a picture.

## Tests

1. `overlay`: yes and no, numbers (all equal too), words (ten of them), empty cells, a wide tile, a column that nobody has.
2. A picture of the example in both views with `--show walk`, with heights, with stand-ins. **Look at them.** No numbers or names over each other at 11 by 11.
3. `strobe render` of a scene with this map: no stand-ins, no flags, no overlay.
4. `Map.test.tsx`: opens as a map; hover tells the cell on a hill; an eye hides a layer and the file stays as it was; Show walk; a change from outside is seen and the view stays where it was; a broken file opens as text with its line. Screenshots at 1500 and 1000 wide.
5. A map of 256 by 256 opens in under a second, and moving over it stays under 12 ms a picture in a release build. The state sent to the window is under 20 kB.

## Left out

Changing anything (930), typed settings (942), importing (955).

## When you are done

- Quick check while working: `cargo test -q -p strobe-map` and `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
