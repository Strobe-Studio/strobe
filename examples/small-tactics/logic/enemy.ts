// The enemy: walks towards the nearest of ours by the cheapest way until it sees them, then shoots. This one
// rule is all there is to it, and the scene plays both sides with it. It knows no clip; the map and the guns
// come in as arguments, so a rule test can run in Node too.

import type { Battle, GameMap, Guns, Soldier } from "./rules.ts";
import { foeOf, living, shoot, walk } from "./rules.ts";

/** The cells other soldiers stand on, so a way avoids them and nobody shares a cell. The one it walks towards is
 * left out, or the way could never reach it. */
function others(b: Battle, s: Soldier, towards?: Soldier): [number, number][] {
  return b.soldiers
    .filter((o) => o.id !== s.id && o.health > 0 && o !== towards)
    .map((o) => [o.col, o.row] as [number, number]);
}

/** The nearest foe by the cheapest way: the one whose way has the fewest cells, the first of equal length. */
function nearest(b: Battle, m: GameMap, s: Soldier): { foe: Soldier; way: [number, number][] } | null {
  let best: { foe: Soldier; way: [number, number][] } | null = null;
  for (const f of living(b, foeOf(s.side))) {
    const way = m.path([s.col, s.row], [f.col, f.row], { avoid: others(b, s, f), most: 4000 });
    if (way && (!best || way.length < best.way.length)) best = { foe: f, way };
  }
  return best;
}

/** One soldier's turn. It shoots a foe that is in its gun's range and in its sight; otherwise it walks towards
 * the nearest foe by the cheapest way, stopping short of its cell. It may walk once and shoot once in a turn,
 * and what it has already done this turn it does not do again. */
export function act(b: Battle, m: GameMap, guns: Guns, s: Soldier, roll: () => number): void {
  if (b.winner !== null || s.health <= 0) return;
  if (shoot(b, m, guns, s, roll) !== null) return;
  const way = nearest(b, m, s);
  if (way) walk(b, m, s, way.way);
}