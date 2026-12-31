# Map editor view and page state
<!-- dangle: depends=930 -->

This is part 2 of the old plan 930. Engine state and commands are 930, the page is 932, extras are 933. Do not write them here.

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `ext/strobe-native/src/map.rs`, `ext/strobe-native/src/lib.rs`, `src/map.ts`, `src/map.tsx`, `crates/strobe-player/src/map.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 610 is not landed in this chain.** Follow how scenes and 922 draw pictures; do not wait for `Bitmaps` or `src/pixels.ts`.

## Goal

Draw the map editor's overlays in the existing `strobe/map` view and carry the editor state in `src/map.ts`, so the page can use it.

## Files

- `ext/strobe-native/src/map.rs`
- `ext/strobe-native/src/lib.rs` — four functions on `Studio`
- `src/map.ts` — the state
- `Map.test.tsx` — view/state tests

## The view

`strobe/map` draws with the player's `map.rs` on the stage's dark page, then:

- the grid as thin lines on the tops of the cells, following heights, white at 12%; from 8 points a tile upwards;
- the cell under the pointer: its outline on its top at its height, 2 points, in the accent color, and the tile in hand at half strength in its place. For wide tiles all their cells; red when it does not fit;
- the selection as a dashed outline;
- layers in front of the current one at a third of their strength **while a tool is painting under them**;
- the overlay of 922, which follows each stroke while one paints.

The state in `src/map.ts` gains what 930's state sends: map name, size, view, layers, current layer, tool, tile in hand, selection, cell under pointer with height and tiles, selected things, `canUndo`, `canRedo`, `dirty`, `conflict`, `revision`, `zoom`. **Do not send rows to the window.** The existing `strobe/map` props gain what the view needs for pointer, grid, overlay, current layer and tool.

## Tests

Extend `Map.test.tsx`:

- Open the example map; hover a cell on a hill and check the state says that cell and height, not the cell behind.
- Pick a tile: the pointer state carries it and the view draw is requested with the pointer outline and tile in hand.
- Start painting under a front layer: the view receives the front layer dimmed; after the stroke it is back to full strength.
- With the grid on, the view draws grid lines following heights.
- Save a picture at 1500 by 920 and at 1000 by 640 and leave their paths in the test report for a person. Do not claim to have judged them.

Run with `bin/hidden nsh test --target linux Map.test.tsx`.

## Left out

Page tools, layers, tiles and properties panel (932), new maps/stamps/Play/notes (933), objects (940–945).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
