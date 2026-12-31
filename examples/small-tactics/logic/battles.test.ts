// Two hundred whole battles, the enemy's rule playing both sides. This file uses `many`, so it runs under
// `strobe test` and not in Node; the rule tests that Node can run are in rules.test.ts and enemy.test.ts.
//
// Each battle must hold to its limits: it ends, nobody stands in a wall or on another's cell, health and turns
// stay within their bounds, and a seed played twice gives the same battle. The map is a plain thing with a few
// walls, so the rules are tested on a battlefield of their own and not the example's.

import assert from "node:assert/strict";
import { many } from "strobe/test";
import { random } from "strobe";
import type { Battle, GameMap, Seed } from "./rules.ts";
import { HEALTH, MOST, begin, endTurn, living } from "./rules.ts";
import { act } from "./enemy.ts";
import { guns as readGuns } from "./guns.ts";

/** The guns of data/guns.csv, read once for every game. */
const theGuns = readGuns();

/** The four soldiers every battle begins with, as the example's map sets them. */
const seeds: Seed[] = [
  { id: "ally-1", side: "ally", col: 2, row: 9, gun: "rifle" },
  { id: "ally-2", side: "ally", col: 4, row: 9, gun: "pistol" },
  { id: "enemy-1", side: "enemy", col: 6, row: 1, gun: "shotgun" },
  { id: "enemy-2", side: "enemy", col: 8, row: 1, gun: "rifle" },
];

/** How wide and tall the battlefield is. */
const SIZE = 11;

/** The cells a wall stands on. */
const WALLS = new Set(["3,3", "3,4", "4,4", "5,3", "7,7", "8,7"]);

const at = (col: number, row: number) => `${col},${row}`;

/**
 * A battlefield of its own: open everywhere but the walls, where a way cannot go and nothing can be seen over.
 * A way is found breadth first, so it is the cheapest and it never crosses a wall or another soldier.
 */
function battlefield(): GameMap {
  return {
    is: () => true,
    sees: (from, to) => !WALLS.has(at(from[0], from[1])) && !WALLS.has(at(to[0], to[1])),
    path: (from, to, options) => {
      const avoid = new Set((options?.avoid ?? []).map(([c, r]) => at(c, r)));
      const closed = (col: number, row: number) => col < 0 || row < 0 || col >= SIZE || row >= SIZE || WALLS.has(at(col, row)) || avoid.has(at(col, row));
      const came = new Map<string, string | null>([[at(from[0], from[1]), null]]);
      const queue: [number, number][] = [[from[0], from[1]]];
      let found = false;
      while (queue.length > 0 && !found) {
        const [col, row] = queue.shift()!;
        for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          const nc = col + dc, nr = row + dr, key = at(nc, nr);
          if (came.has(key) || (closed(nc, nr) && !(nc === to[0] && nr === to[1]))) continue;
          came.set(key, at(col, row));
          if (nc === to[0] && nr === to[1]) { found = true; break; }
          queue.push([nc, nr]);
        }
      }
      if (!came.has(at(to[0], to[1]))) return null;
      const way: [number, number][] = [];
      let step: string | null = at(to[0], to[1]);
      while (step !== null && step !== at(from[0], from[1])) {
        const [col, row] = step.split(",").map(Number);
        way.push([col, row]);
        step = came.get(step) ?? null;
      }
      way.reverse();
      return way;
    },
  };
}

/** Plays one whole battle from a seed, the enemy's rule on both sides, and gives what became of it. */
function play(seed: number): Battle {
  random.seed = seed;
  const b = begin("battle", seeds);
  const m = battlefield();
  let guard = 0;
  while (b.winner === null && guard < 4 * MOST) {
    guard += 1;
    for (const soldier of living(b, b.side)) act(b, m, theGuns, soldier, random);
    endTurn(b);
  }
  return b;
}

many("two hundred whole battles hold to their limits", 200, (seed) => {
  const b = play(seed);
  assert.notEqual(b.winner, null, `seed ${seed}: the battle ends`);
  assert.ok(b.turn <= MOST, `seed ${seed}: turn ${b.turn} is within ${MOST}`);
  const seen = new Set<string>();
  for (const soldier of b.soldiers) {
    assert.ok(soldier.health >= 0 && soldier.health <= HEALTH, `seed ${seed}: ${soldier.id} health ${soldier.health} is within 0 and ${HEALTH}`);
    assert.ok(soldier.col >= 0 && soldier.col < SIZE && soldier.row >= 0 && soldier.row < SIZE, `seed ${seed}: ${soldier.id} is on the map`);
    if (soldier.health > 0) {
      assert.ok(!WALLS.has(at(soldier.col, soldier.row)), `seed ${seed}: ${soldier.id} does not stand in a wall`);
      const cell = at(soldier.col, soldier.row);
      assert.ok(!seen.has(cell), `seed ${seed}: ${soldier.id} does not share a cell`);
      seen.add(cell);
    }
  }
  // The same seed played again must give the same battle, for chance comes from the seed alone.
  assert.deepEqual(play(seed), b, `seed ${seed}: a seed played twice is the same`);
});