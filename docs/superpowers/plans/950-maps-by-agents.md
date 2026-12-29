# Maps by agents: look, change, check and picture
<!-- dangle: depends=953 -->

Carries out "An agent can make a map, or fill in a selected area" of `docs/design/maps.md`, commands side.

This is part 1 of the old plan 950. The window hand-over is 954. Do not write it here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/command-line.md`, `docs/design/settings.md` ("Adding a setting or a command"), `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/main.rs`, `crates/strobe-cli/src/tools.rs` (plan 067 exists), `crates/strobe-map/src/check.rs` (`reach`, `Limits`) and `edit.rs` (`Change`). Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

`strobe map picture` is there since 922, and kinds and objects are listed since 942–943. Paths, groups and picture layers (944, 946) belong in what `look` prints, in one line each.

## Goal

An agent can read a map in short, change it safely, prove it can be walked, and see where things are. Everything works in the shell and over MCP.

## Files

- `crates/strobe-cli/src/main.rs` and new `crates/strobe-cli/src/map.rs`
- new `crates/strobe-core/src/map_summary.rs`
- `crates/strobe-cli/src/tools.rs` — add the map tools to the one list (067), so MCP has them too
- new `crates/strobe-cli/tests/map.rs`
- the template's `maps` skill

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

## Changing, creating and checking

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

Each command follows `docs/design/command-line.md`: help with examples that run, mistakes with a next step, `--try` where it changes much.

## The skill

Update the template's `maps` skill, in this order, in under 60 lines:

1. `look`, then `look --area` for the part you change.
2. Plan in words first: where it begins, where it ends, one main way, one or two side ways with something to find.
3. Make the ground, then heights, then things, then objects. Small areas of at most 20 by 20 at a time.
4. Use `box`, `line` and `fill` for large plain parts and rows of text for detail. Count the letters.
5. `check --from start --to exit` after each step. `picture` at the end, and look at it: is the way easy to see? Is anything important hidden behind something tall?
6. A tall thing hides the cells behind it (smaller column and row) in the isometric view. Never put a pickup there.

## Tests

In `crates/strobe-cli/tests/map.rs`:

1. The commands above on the example, and their exit codes.
2. A map cut in two by water: the message names the right cell. With `--can-swim water` there is a way.
3. An area put back with one row too short: refused, file unchanged. With good rows: nothing outside changed, compared cell by cell.
4. `look` on the largest map takes under a second and is under 30 lines.
5. `map new` and `strobe check`: nothing found.
6. Help output for the map tools includes examples that run; the MCP tool list stays in sync.

## Left out

The window Copy for an agent and Note (954), generating with fixed recipes (caves, mazes), making the tiles themselves.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test map`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
