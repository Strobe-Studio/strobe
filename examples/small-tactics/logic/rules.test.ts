// The rules, tested in Node. A rule test knows no game, so the map and the guns come in as plain things:
// an open map where nothing hides and a way is the straight line of cells, and guns with a sure chance.

import { test } from "node:test";
import assert from "node:assert/strict";
import type { GameMap, Guns } from "./rules.ts";
import { HEALTH, MOST, PACE, begin, endTurn, living, shoot, walk, winner } from "./rules.ts";

/** A map that is open everywhere: nothing hides, and a way is the straight line of cells. */
function openMap(): GameMap {
  return {
    is: () => true,
    sees: () => true,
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

/** Guns as a test sets them: a sure chance, so every shot hits. */
const guns: Guns = {
  none: { range: 0, damage: 0, chance: 0, shots: 0 },
  pistol: { range: 3, damage: 2, chance: 100, shots: 1 },
  rifle: { range: 5, damage: 4, chance: 100, shots: 1 },
  shotgun: { range: 1, damage: 6, chance: 100, shots: 2 },
};

const roll = () => 0;

test("a battle begins with everyone at full health, the ally first", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 5, row: 5, gun: "pistol" },
  ]);
  assert.equal(b.map, "battle");
  assert.equal(b.turn, 0);
  assert.equal(b.side, "ally");
  assert.equal(b.winner, null);
  assert.equal(b.soldiers.length, 2);
  assert.equal(b.soldiers[0].health, HEALTH);
  assert.equal(b.soldiers[0].moved, false);
  assert.equal(b.soldiers[0].shot, false);
});

test("a soldier shoots a foe in range and sight, and the damage comes off its health", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 3, row: 1, gun: "pistol" },
  ]);
  const shot = shoot(b, openMap(), guns, b.soldiers[0], roll);
  assert.ok(shot);
  assert.equal(shot.hit, true);
  assert.equal(shot.damage, 4);
  assert.equal(shot.target.id, "enemy-1");
  assert.equal(b.soldiers[1].health, HEALTH - 4);
  assert.equal(b.soldiers[0].shot, true);
});

test("a soldier behind a wall cannot be hit", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 3, row: 1, gun: "pistol" },
  ]);
  const wall: GameMap = { ...openMap(), sees: () => false };
  assert.equal(shoot(b, wall, guns, b.soldiers[0], roll), null);
  assert.equal(b.soldiers[1].health, HEALTH);
  assert.equal(b.soldiers[0].shot, false);
});

test("a foe out of range cannot be shot", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "pistol" },
    { id: "enemy-1", side: "enemy", col: 5, row: 1, gun: "rifle" },
  ]);
  assert.equal(shoot(b, openMap(), guns, b.soldiers[0], roll), null);
  assert.equal(b.soldiers[1].health, HEALTH);
});

test("a gun that cannot fire cannot shoot", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "none" },
    { id: "enemy-1", side: "enemy", col: 2, row: 1, gun: "pistol" },
  ]);
  assert.equal(shoot(b, openMap(), guns, b.soldiers[0], roll), null);
});

test("a soldier may shoot once in a turn", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 2, row: 1, gun: "pistol" },
  ]);
  const m = openMap();
  assert.ok(shoot(b, m, guns, b.soldiers[0], roll));
  assert.equal(shoot(b, m, guns, b.soldiers[0], roll), null);
  assert.equal(b.soldiers[1].health, HEALTH - 4);
});

test("a soldier may walk once in a turn", () => {
  const b = begin("battle", [{ id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" }]);
  const m = openMap();
  assert.equal(walk(b, m, b.soldiers[0], [[2, 1], [3, 1]]), 2);
  assert.equal(b.soldiers[0].col, 3);
  assert.equal(walk(b, m, b.soldiers[0], [[4, 1]]), 0);
  assert.equal(b.soldiers[0].col, 3);
});

test("a walk goes no more than a pace", () => {
  const b = begin("battle", [{ id: "ally-1", side: "ally", col: 0, row: 0, gun: "rifle" }]);
  const m = openMap();
  assert.equal(walk(b, m, b.soldiers[0], [[1, 0], [2, 0], [3, 0], [4, 0], [5, 0]]), PACE);
  assert.equal(b.soldiers[0].col, PACE);
});

test("a walk stops short of a cell another soldier stands on", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 3, row: 1, gun: "pistol" },
  ]);
  assert.equal(walk(b, openMap(), b.soldiers[0], [[2, 1], [3, 1]]), 1);
  assert.equal(b.soldiers[0].col, 2);
});

test("the turn ends and the other side acts, then flags clear and a whole turn passes", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 5, row: 5, gun: "pistol" },
  ]);
  b.soldiers[0].shot = true;
  endTurn(b);
  assert.equal(b.side, "enemy");
  assert.equal(b.turn, 0);
  assert.equal(b.soldiers[0].shot, false);
  endTurn(b);
  assert.equal(b.side, "ally");
  assert.equal(b.turn, 1);
});

test("a side with no soldiers left loses", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 5, row: 5, gun: "pistol" },
  ]);
  b.soldiers[1].health = 0;
  assert.equal(winner(b), "ally");
  assert.equal(living(b, "enemy").length, 0);
});

test("after most turns the side with more health wins, or it is a draw", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 5, row: 5, gun: "pistol" },
  ]);
  b.turn = MOST;
  b.soldiers[0].health = 6;
  b.soldiers[1].health = 4;
  assert.equal(winner(b), "ally");
  b.soldiers[0].health = 4;
  b.soldiers[1].health = 4;
  assert.equal(winner(b), null);
});

test("a battle that is over does not act", () => {
  const b = begin("battle", [
    { id: "ally-1", side: "ally", col: 1, row: 1, gun: "rifle" },
    { id: "enemy-1", side: "enemy", col: 5, row: 5, gun: "pistol" },
  ]);
  b.winner = "ally";
  assert.equal(shoot(b, openMap(), guns, b.soldiers[0], roll), null);
  assert.equal(walk(b, openMap(), b.soldiers[0], [[2, 1]]), 0);
});