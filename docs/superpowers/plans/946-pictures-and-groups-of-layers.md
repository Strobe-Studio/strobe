# Picture layers and groups: format, drawing and game code
<!-- dangle: depends=947 -->

Carries out picture layers and groups of layers in `docs/design/maps.md`, engine side.

This is part 1 of the old plan 946. Window UI is 949. Do not write it here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-map/src/format.rs`, `order.rs`, `crates/strobe-player/src/map.rs`, `crates/strobe-core/src/maps.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A drawn sky behind the map, fog in front of it, and a whole floor of a house that is switched off together — in the map format, the drawing, reachability and game code.

## Files

- `crates/strobe-map/src/format.rs`, `edit.rs`
- `crates/strobe-player/src/map.rs`
- `crates/strobe-core/src/maps.rs`, `check.rs`
- `crates/strobe-game/src/maps.rs`
- tests in `crates/strobe-map`, `crates/strobe-player`, `crates/strobe-core`, `crates/strobe-game`

## The format

```yaml
layers:
  sky: {show: library/Sky.clip.yaml, at: [0, 0], follow: 0.3, repeat: across}
  ground:
    name: Ground
    legend: {g: grass}
    rows: |
      gggg
  upstairs-walls:
    group: upstairs
    legend: {w: wall}
    rows: |
      .ww.
groups:
  upstairs: {name: Upstairs, high: 4, hidden: true}
```

- **A picture layer** has `show` (clip, PNG, SVG) in place of `rows`. `at` in scene units from the map's origin. `follow`: how far it moves with the view, 1 as the map (default), 0 not at all. `repeat`: `across`, `down`, `both`. It holds no cells: painting on it is refused in words.
- Every layer may have `opacity` and `tint`, by the names scenes use.
- **A group** has `name`, `hidden`, `locked`, `opacity`, and `high`: its layers and their objects stand that many steps higher. A layer names its `group`. Groups are not nested. Layers of one group need not be neighbours, but the window keeps them together. An object may name a `group` too.
- Order in the file still says what is behind. A picture layer below the first tile layer is behind everything, one above the last in front of everything; in between, it lies on the ground, under all that stands.

## Which tile decides

With floors, "the top tile" is no longer enough for `walk` and for reach. Rule: **layers in a hidden group count for nothing**, neither for reach nor for overlays nor for `m.is`; of the rest the top one counts, as before. Ways between two floors are left out.

Put the rule in one function of `strobe-map`, and use it in 912's, 922's and 570's code.

## For game code

`m.layer("sky")` and `m.group("upstairs")` have `visible` and `alpha`. Hiding a roof when the hero walks in is one line. (The example line for the `maps` skill is added in 949.)

## Tests

1. Round trips; a layer with `rows` and `show`; an unknown group; painting on a picture layer is refused in words.
2. `follow` 0, 0.3, 1 while the view moves; `repeat` leaves no gap at zoom 0.7, 1, 2, checked by reading points of a rendered picture.
3. A hidden group: reach, overlay and `m.is` agree. Shown again: also.
4. A group 4 steps up: a character under it is hidden by it, one on it is not.
5. 32 layers in 6 groups on 256 by 256: a picture still takes under 12 ms. Print it.
6. `m.layer` and `m.group` expose `visible` and `alpha` in a game test.

## Left out

Window layers/groups UI (949), groups in groups, stairs and ways between floors, filters.

## When you are done

- Quick check while working: `cargo test -q -p strobe-map -p strobe-player -p strobe-core` and `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
