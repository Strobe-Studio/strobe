// The enemy's one rule, tested in Node. The map comes in as a plain thing: a way is the straight line of
// cells, and sight is whatever the test says it is.

import { test } from "node:test";
import assert from "node:assert/strict";
import type { GameMap, Guns } from "./rules.ts";
import { HEALTH, PACE, begin, endTurn } from "./rules.ts";
import { act } from "./enemy.ts";

/** A map whose ways are the straight line of cells, and whose sight the test chooses. */
function fakeMap(sees: (from: [number, number], to: [number, number]) => boolean = () => true): GameMap {
  return {
    is: () => true,
    sees,
    path: (from, to) => {
      const way: [number, number][] = [];
      let [c, r] = from;
      while (c !== to[0] || r !== to[1]) {
        c += Math.sign(to[0] - c);
        r += Math.sign(to[1] - r);
        way.push([c, r]);
      }
      return way;
    },
  };
}

const guns: Guns = {
  none: { range: 0, damage: 0, chance: 0, shots: 0 },
  pistol: { range: 3, damage: 2, chance: 100, shots: 1 },
  rifle: { range: 5, damage: 4, chance: 100, shots: 1 },
  shotgun: { range: 1, damage: 6, chance: 100, shots: 2 },
};

const roll = () => 0;

test("out of range, the enemy walks towards the nearest of ours", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 0, row: 0, gun: "rifle" },
    { id: "ally-1", side: "ally", col: 6, row: 0, gun: "pistol" },
  ]);
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[0].col, PACE); // walked a pace towards ally-1
  assert.equal(b.soldiers[0].row, 0);
  assert.equal(b.soldiers[0].moved, true);
  assert.equal(b.soldiers[1].health, HEALTH); // and did not shoot
});

test("in range and in sight, the enemy shoots instead of walking", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 1, row: 0, gun: "rifle" },
    { id: "ally-1", side: "ally", col: 3, row: 0, gun: "pistol" },
  ]);
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[1].health, HEALTH - 4);
  assert.equal(b.soldiers[0].shot, true);
  assert.equal(b.soldiers[0].col, 1); // did not walk
  assert.equal(b.soldiers[0].moved, false);
});

test("a foe behind a wall cannot be shot, so the enemy walks on instead", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 1, row: 0, gun: "rifle" },
    { id: "ally-1", side: "ally", col: 3, row: 0, gun: "pistol" },
  ]);
  act(b, fakeMap(() => false), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[1].health, HEALTH); // not hit
  assert.equal(b.soldiers[0].shot, false);
  assert.equal(b.soldiers[0].col, 2); // walked towards, stopping short
});

test("the enemy walks towards the nearest foe, not the farthest", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 0, row: 0, gun: "none" },
    { id: "ally-1", side: "ally", col: 2, row: 0, gun: "pistol" },
    { id: "ally-2", side: "ally", col: 0, row: 8, gun: "pistol" },
  ]);
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[0].col, 1); // towards ally-1, stopping short of its cell
  assert.equal(b.soldiers[0].row, 0);
  assert.equal(b.soldiers[1].health, HEALTH); // a gun that cannot fire does not shoot
});

test("the whole gun fires at an adjacent foe, and the damage is capped at its health", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 0, row: 0, gun: "shotgun" },
    { id: "ally-1", side: "ally", col: 1, row: 0, gun: "pistol" },
  ]);
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[0].col, 0); // shot, did not walk
  assert.equal(b.soldiers[1].health, 0); // shotgun, two sure shots, capped at the health it had
});

test("a way reaches a foe even when other soldiers stand in the way", () => {
  // The way must not step on another soldier, but it must still reach the foe it walks towards: the foe's own
  // cell is not avoided. A map that turns away any way whose goal is avoided proves it.
  const careful: GameMap = {
    is: () => true,
    sees: () => true,
    path: (from, to, options) => {
      if ((options?.avoid ?? []).some(([c, r]) => c === to[0] && r === to[1])) return null;
      const way: [number, number][] = [];
      let [c, r] = from;
      while (c !== to[0] || r !== to[1]) {
        c += Math.sign(to[0] - c);
        r += Math.sign(to[1] - r);
        way.push([c, r]);
      }
      return way;
    },
  };
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 0, row: 0, gun: "none" },
    { id: "ally-1", side: "ally", col: 6, row: 0, gun: "pistol" },
    { id: "ally-2", side: "ally", col: 0, row: 8, gun: "pistol" },
  ]);
  act(b, careful, guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[0].col, PACE); // walked towards ally-1, the nearest foe
  assert.equal(b.soldiers[0].row, 0);
});

test("the enemy may walk once in a turn", () => {
  const b = begin("battle", [
    { id: "enemy-1", side: "enemy", col: 0, row: 0, gun: "none" },
    { id: "ally-1", side: "ally", col: 8, row: 0, gun: "pistol" },
  ]);
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  const col = b.soldiers[0].col;
  act(b, fakeMap(), guns, b.soldiers[0], roll);
  assert.equal(b.soldiers[0].col, col); // did not walk again
});

test("both sides act by the one rule, and a whole battle ends", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 0, row: 0, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 0, row: 6, gun: "rifle" },
  ]);
  const m = fakeMap();
  let guard = 0;
  while (b.winner === null && guard < 200) {
    guard += 1;
    for (const s of b.soldiers) if (s.side === b.side && s.health > 0) act(b, m, guns, s, roll);
    endTurn(b);
  }
  assert.notEqual(b.winner, null);
  assert.ok(b.turn <= 40);
});