// The battle scene: it shows the map, sets the soldiers the battle begins with, and plays the turns by the
// rules and the enemy. The battle is one plain object (logic/rules); the clips are moved to match. A play
// script can read it: battle.winner, battle.side, battle.turn, battle.soldiers.0.health.

import { Scene, random } from "strobe";
import type { Battle, GameMap, Guns, Seed, Soldier } from "../logic/rules";
import { begin, endTurn, living } from "../logic/rules";
import { act } from "../logic/enemy";
import { guns } from "../logic/guns";

// How many steps between turns, so a battle can be watched and a script can wait for it.
const GAP = 6;

/** What a script may change before the battle: a soldier's place or gun, by its id. */
type Given = { id: string; col?: number; row?: number; gun?: string };

export default class BattleScene extends Scene<"battle"> {
  battle: Battle = begin("battle", []);
  guns: Guns = {};
  clips: Soldier[] = [];
  tick = 0;
  given: Given[] = [];
  built = false;

  start(data?: { soldiers?: Given[] }) {
    this.guns = guns();
    this.given = data?.soldiers ?? [];
    this.tick = 0;
  }

  update() {
    if (!this.built) {
      const soldiers = this.ground.objects("Soldier");
      if (soldiers.length === 0) return; // the map has not been made yet
      this.build(soldiers);
      this.built = true;
    }
    if (this.battle.winner !== null) return;
    this.tick += 1;
    if (this.tick % GAP !== 0) return;
    for (const soldier of living(this.battle, this.battle.side)) act(this.battle, this.ground as unknown as GameMap, this.guns, soldier, random);
    this.sync();
    endTurn(this.battle);
  }

  /** Sets the battle up from the soldier clips, with what a script gave. */
  build(clips: Soldier[]) {
    const seeds: Seed[] = clips.map((clip) => ({
      id: clip.name,
      side: clip.side === "enemy" ? "enemy" : "ally",
      col: Math.round(clip.col),
      row: Math.round(clip.row),
      gun: clip.gun ?? "none",
    }));
    for (const given of this.given) {
      const seed = seeds.find((s) => s.id === given.id);
      if (!seed) continue;
      if (given.col !== undefined) seed.col = given.col;
      if (given.row !== undefined) seed.row = given.row;
      if (given.gun !== undefined) seed.gun = given.gun;
    }
    this.battle = begin("battle", seeds);
    this.clips = clips;
    this.sync();
  }

  /** Moves each clip to where its soldier is, and hides the ones that fell. */
  sync() {
    for (const clip of this.clips) {
      const soldier = this.battle.soldiers.find((s) => s.id === clip.name);
      if (!soldier) continue;
      clip.col = soldier.col;
      clip.row = soldier.row;
      clip.visible = soldier.health > 0;
    }
  }
}