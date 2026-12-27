# Touching things and stopping at walls
<!-- dangle: depends=535 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`touches`, `contains` and `move` with walls. Enough for collecting coins, hitting enemies and walking against walls. Not physics.

Files: new `crates/strobe-game/src/touch.rs`, `src/world.rs`, `src/host.rs`, `js/strobe.js`, new `tests/touch.rs`; `crates/strobe-code/types/strobe.d.ts`; the template's `game-code` skill.

## What a clip's body is

In this order, the first that is there:

1. What is on the layer **`hit`** of the clip, on the frame it shows (not drawn, 505). Several shapes are several parts.
2. The box around its painted shapes on the frame it shows, in its own coordinates, turned with it. For an instance with one plain ellipse: that ellipse.

So a hero gets a `hit` layer with one box at his feet, and his waving arm does not bump into walls. A shape on `hit` counts as: `rect` a four-cornered shape, `ellipse` a polygon of 16 corners, `path` its outline flattened to 0.5 units, cut into convex pieces (ear clipping, then joining, or keep triangles). Kept for each clip and frame in its own coordinates and turned into the scene's when asked.

## Asking

```ts
this.touches(this.scene.wall)          // boolean
this.touches("Coin")                   // the first Coin that is touched, or undefined
this.touching("Enemy")                 // all of them, nearest first
this.contains(pointer.x, pointer.y)    // in the scene's coordinates, by the outline
this.distance(other)                   // between the pivots
```

- Convex against convex by separating axes. Touching with an edge alone is **not** touching: a box on the floor does not touch it. At least 0.01 units of overlap.
- Invisible clips count (a hidden wall is useful); ones that are gone, and the clip itself with everything inside it and around it, do not.
- **Fast enough:** boxes along the axes first. For names, sort all of a class into a grid of cells as large as twice the average, made anew once in a step and only when asked for. 500 against 500 in under 1 ms in a release build.
- **Quick things that pass through:** `touches` looks at the place now. The skill says: for a bullet use `move`.

Events in the same way as others: `on("touch:Coin", (coin) => …)` when it begins, `on("leave:Coin", …)` when it ends or the coin goes. Looked at after all `update`s, only for pairs somebody listens to, in the order of the walk. (The rule cards of plan 970 use this.)

## Moving with walls

```ts
const hit = this.move(dx, dy, "Wall");        // or a list: ["Wall", this.scene.door]
hit.x; hit.y;                                  // what stopped it on this axis, or null
hit.floor;                                     // stands on something: stopped while moving down
```

- Bodies here are the **boxes along the axes** around the `hit` parts, for the mover and for walls, except **slopes**: a wall whose `hit` is a triangle or a turned box is met by its real outline when moving down or along it, up to 45 degrees, so that a hero walks up a ramp. Keep it to: move x; if blocked, try the same with up to `|dx|` higher; then move y.
- First x, then y, each to the nearest contact (swept, so nothing is skipped at any speed), with a gap of 0.01. It slides along a wall by itself.
- It starts inside a wall already: moving out is allowed, deeper in is not. Never throws it across the room.
- `{ oneWay: "Platform" }`: stopped only from above, and only when its feet were above before.
- `move` changes `x` and `y` of the clip, in what holds it. Holders may be moved, not turned: for a turned one, an error: "move works only in a holder that is not turned."
- Things that carry (a moving platform) are left to the game; the skill shows six lines for it.

Maps have walls of their own: 570.

## Tests

- Boxes: apart, corner to corner, edge to edge, 0.02 deep, turned by 45 degrees, in a flipped and stretched holder.
- An ellipse in the corner of a box where the boxes overlap and the outlines do not.
- A star as a path: the middle, a point between two of its arms.
- 2,000 random pairs of convex shapes against a slow method (points of a fine grid).
- `move`: into a wall at 10,000 units a second; along it; a corner; a gap exactly as wide; out of a wall; one-way from below and above; up a ramp and down again without leaving it.
- A room of 200 walls and a walker with random moves for 10,000 steps: never deeper than 0.01 in a wall, and never through one.
- `touch:` and `leave:` once each, also when the coin is removed in the event.
- Equal results in the browser: add this room to the comparison test of 525.
- 500 against 500: print the time.

## Left out

Weight, springs, joints, bouncing off, light. A game that needs real physics is told so in the skill, and none is offered yet.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
