# Maps made or filled in by an agent

<!-- dangle: depends=948 -->

Carries out "An agent can make a map, or fill in a selected area" of `docs/design/maps.md`.

**Goal:** an agent can read a map in short, change it safely, prove that it can be walked, and see a picture. A person can select an area and hand it over.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/main.rs`, `crates/strobe-map/src/check.rs` (`reach`, `Limits`) and `edit.rs` (`Change`).

`strobe map picture` is there since 922, and kinds and objects are listed since 942. Paths, groups and picture layers (944, 946) belong in what `look` prints, in one line each.

It works with any agent in a terminal. If `crates/strobe-cli/src/tools.rs` exists by now (plan 067), add these as tools to its list; if not, add them to the command line in the same form, so that 067 can take them over.

## Files

`crates/strobe-cli/src/main.rs` and new `map.rs`; new `crates/strobe-core/src/map_summary.rs`; `src/map.tsx`; `crates/strobe-cli/tests/map.rs`; the template's `maps` skill.

## Reading

```sh
strobe map look levels/hill.map.yaml                    # in short
strobe map look levels/hill.map.yaml --area 10,4,20,12  # these cells, with numbers along the edges
```

```
Hill, 48 by 32, isometric 64 by 32, 3 heights
Tile set levels/meadow.tiles.csv: grass water road ramp-north tree house
Ground: grass 1,204, water 260, road 72
Things: tree 41, house 3
Objects: start (1,2), exit (44,30), coin 12, area trap (3,3)
From start one can reach 1,180 of 1,536 cells, the exit, and 11 of 12 coins. Not coin-7 (40,2).
```

With `--area`, each layer as rows with column numbers above and row numbers at the left, then the objects inside. At most 80 by 60 cells; more is refused with the advice to ask for parts.

## Changing

```sh
strobe map change levels/hill.map.yaml '{"do":"box","layer":"ground","from":[2,2],"to":[6,4],"tile":"water"}'
strobe map change levels/hill.map.yaml --area 10,4,20,12 - < rows.txt
```

- The first form takes any `Change`, several in a row; all or nothing, saved with the stamp, and the answer says how many cells changed on which layer.
- The second form replaces an area of one layer with rows of text in the map's own letters (`--layer`, first layer when left out). Rows that are too short or too long are an error with the row's number: this is the mistake language models make most. Nothing outside the area can change.
- `--keep things`: leave cells alone that hold something on that layer.

```sh
strobe map new levels/cave.map.yaml --size 40x30 --tiles levels/cave.tiles.csv --view iso --fill rock
strobe map check levels/hill.map.yaml --from start --to exit
strobe map picture levels/hill.map.yaml --area 10,4,20,12 --out /tmp/area.png
```

`check --from --to` ends with 0 when there is a way, and else with 1 and where it stops: "From start one gets as far as (22,14). Water is in the way at (23,14)." The nearest reached cell to the goal, and what blocks beside it. `--jump 2` allows steps of that height, `--can-swim water` lets those tiles count as walkable.

`picture` draws the numbers of columns and rows along the edges of the area, small, so that an agent can say where something is wrong.

## In the window

Select an area with M, then right press: **Copy for an agent**. It puts on the clipboard, ready to paste into any agent:

```
In levels/hill.map.yaml, fill in columns 10 to 20, rows 4 to 12.
Change nothing outside. Read the skill in .agents/skills/maps first.
See it with: strobe map look levels/hill.map.yaml --area 10,4,20,12
What I want: 
```

**Note** in the same menu makes a note of the area (`cells`, 074), which agents find with `strobe notes`. The open map takes in the change from outside as one undo step (930 has this already), so Undo gives the old area back.

## The skill

Add to `maps`, in this order, in under 60 lines:

1. `look`, then `look --area` for the part you change.
2. Plan in words first: where it begins, where it ends, one main way, one or two side ways with something to find.
3. Make the ground, then heights, then things, then objects. Small areas of at most 20 by 20 at a time.
4. Use `box`, `line` and `fill` for large plain parts and rows of text for detail. Count the letters.
5. `check --from start --to exit` after each step. `picture` at the end, and look at it: is the way easy to see? Is anything important hidden behind something tall?
6. A tall thing hides the cells behind it (smaller column and row) in the isometric view. Never put a pickup there.

## Tests

1. The commands above on the example, and their exit codes.
2. A map cut in two by water: the message names the right cell. With `--can-swim water` there is a way.
3. An area put back with one row too short: refused, file unchanged. With good rows: nothing outside changed, compared cell by cell.
4. `look` on the largest map takes under a second and is under 30 lines.
5. `map new` and `strobe check`: nothing found.
6. By hand, if an agent is at hand in a terminal: "Fill columns 10 to 20 with a small village by the river." Put the picture and how many tries it took in the report.

## Left out

Generating with fixed recipes (caves, mazes), making the tiles themselves.
