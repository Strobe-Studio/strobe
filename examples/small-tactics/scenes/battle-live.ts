// The live battle: the player leads the allies by pressing, and the enemy plays itself by the rules. The
// battle is one plain object (logic/rules) and the clips are moved to match it; no rule logic is here, it is
// all in logic/. A play script or the window can read it: battle.winner, battle.side, battle.turn.

import { Scene, random, pointer } from "strobe";
import type { Battle, GameMap, Guns, Seed, Side } from "../logic/rules";
import { HEALTH, PACE, begin, endTurn as endTheTurn, foeOf, living, shoot, walk as walkBy, winner } from "../logic/rules";
import { act } from "../logic/enemy";
import { guns as readGuns } from "../logic/guns";

// How many steps between the enemy's acts, so a battle can be watched and a script can wait for it.
const GAP = 6;
// The colours of the marks: where the chosen one may walk, and whom it may hit.
const MOVE = "#3b82f6";
const AIM = "#ef4444";
// How long a flying number lives, in steps, and how far it rises.
const LIFE = 30;
const RISE = 40;

/** A soldier clip on the map. The engine makes these and there is no type for them, so they are loose here. */
type Troop = any;

export default class BattleLive extends Scene<"battle-live"> {
  battle: Battle = begin("battle", []);
  guns: Guns = {};
  /** The soldier clips, in the order the map made them. */
  troops: Troop[] = [];
  /** Where each soldier began, so Again can put them back. */
  seeds: Seed[] = [];
  tick = 0;
  built = false;
  /** The ally that is chosen, or null. */
  chosen: Troop | null = null;
  /** The cells the chosen one may walk to, and the foes it may hit. */
  cells: [number, number][] = [];
  foes: Troop[] = [];
  /** Things that fly or flash and then go: a number, a flash, a puff. */
  effects: { clip: Troop; x: number; y: number; left: number }[] = [];
  /** The scene's settings, read and written by name. */
  message: string;
  endText: string;

  start() {
    this.guns = readGuns();
    this.tick = 0;
    this.built = false;
    this.chosen = null;
    this.cells = [];
    this.foes = [];
    this.effects = [];
  }

  update() {
    if (!this.built) {
      const troops = this.ground.objects("Soldier");
      if (troops.length === 0) return; // the map has not been made yet
      this.build(troops);
      this.built = true;
      return;
    }
    this.tick += 1;
    // The enemy side plays itself, one act every few steps, then the turn passes back to the player.
    if (this.battle.winner === null && this.battle.side === "enemy" && this.tick % GAP === 0) {
      for (const soldier of living(this.battle, "enemy")) act(this.battle, this.ground as unknown as GameMap, this.guns, soldier, random);
      this.sync();
      endTheTurn(this.battle);
      this.over();
    }
    this.fly();
    this.bars();
    this.word();
  }

  /** Sets the battle up from the soldier clips and keeps where each began. */
  build(troops: Troop[]) {
    this.troops = troops;
    this.seeds = troops.map((clip) => ({
      id: clip.name,
      side: (clip.side === "enemy" ? "enemy" : "ally") as Side,
      col: Math.round(clip.col),
      row: Math.round(clip.row),
      gun: clip.gun ?? "none",
    }));
    this.battle = begin("battle", this.seeds);
    this.sync();
    this.wire();
    this.word();
  }

  /** Lets the pointer choose an ally, shoot a foe, or walk to a tile. */
  wire() {
    for (const clip of this.troops) {
      if (clip.side === "ally") clip.on("press", () => this.choose(clip));
      else clip.on("press", () => this.shootAt(clip));
    }
    this.ground.on("press", () => this.pressTile());
  }

  /** Walks the chosen one to the tile under the pointer, when it is one it may go to. */
  pressTile() {
    const to = this.ground.toTile(pointer.x, pointer.y);
    if (!to || !this.chosen) return;
    const col = to.col ?? to[0], row = to.row ?? to[1];
    if (!this.cells.some((cell) => cell[0] === col && cell[1] === row)) return;
    this.walkTo(col, row);
  }

  /** Moves each clip to where its soldier is, and hides the ones that fell. */
  sync() {
    for (const clip of this.troops) {
      const soldier = this.battle.soldiers.find((s) => s.id === clip.name);
      if (!soldier) continue;
      clip.col = soldier.col;
      clip.row = soldier.row;
      clip.visible = soldier.health > 0;
    }
  }

  /** The soldier a clip is, by its name. */
  troopOf(name: string): Troop | undefined {
    return this.troops.find((clip) => clip.name === name);
  }

  /** Chooses an ally and shows where it may go and whom it may hit. */
  choose(clip: Troop) {
    const soldier = this.battle.soldiers.find((s) => s.id === clip.name);
    if (!soldier || soldier.health <= 0) return;
    this.clear();
    this.chosen = clip;
    console.log("chose", clip.name);
    // Where it may walk this turn, if it has not walked yet.
    if (!soldier.moved) {
      const area = this.ground.reach([soldier.col, soldier.row], { steps: PACE });
      this.cells = area.cells;
      this.ground.mark("move", this.cells, { color: MOVE, alpha: 0.45 });
    }
    // Whom it may hit this turn, if it has not shot yet: a foe in the gun's range and in sight.
    const gun = this.guns[soldier.gun];
    if (!soldier.shot && gun && gun.range >= 1 && gun.shots >= 1) {
      for (const foe of living(this.battle, foeOf(soldier.side))) {
        const fclip = this.troopOf(foe.id);
        if (!fclip) continue;
        const far = Math.hypot(foe.col - soldier.col, foe.row - soldier.row);
        if (far <= gun.range && this.ground.sees([soldier.col, soldier.row], [foe.col, foe.row])) this.foes.push(fclip);
      }
      this.ground.mark("aim", this.foes.map((f) => [f.col, f.row]), { color: AIM, alpha: 0.5 });
    }
  }

  /** Takes the marks away and lets go of the chosen one. */
  clear() {
    this.ground.mark(null);
    this.chosen = null;
    this.cells = [];
    this.foes = [];
  }

  /** Walks the chosen one to a cell, by the rules, and then lets go of it. */
  async walkTo(col: number, row: number) {
    const clip = this.chosen;
    const soldier = clip && this.battle.soldiers.find((s) => s.id === clip.name);
    if (!clip || !soldier) return;
    // The way is already the list of cells to walk, without where the soldier stands, so it goes to both the rules and the walk.
    const way = this.ground.reach([soldier.col, soldier.row], { steps: PACE }).way(col, row);
    this.clear();
    if (!way) return;
    const moved = walkBy(this.battle, this.ground as unknown as GameMap, soldier, way);
    if (moved === 0) return;
    console.log("walked", clip.name, col, row);
    await clip.walk(this.ground, way, { speed: 2 });
    this.sync();
    this.over();
  }

  /** Makes the chosen one shoot at a foe, by the rules, and shows what happened. */
  shootAt(foe: Troop) {
    const clip = this.chosen;
    const soldier = clip && this.battle.soldiers.find((s) => s.id === clip.name);
    if (!clip || !soldier) return;
    const shot = shoot(this.battle, this.ground as unknown as GameMap, this.guns, soldier, random);
    this.clear();
    if (!shot) return;
    console.log("shot", shot.shooter.id, "at", shot.target.id, shot.damage);
    this.sound("shot", { volume: 0.6 });
    this.flash(shot.target);
    this.number(shot.target, shot.damage);
    this.sync();
    this.over();
  }

  /** A flash and a puff at a clip, and a number that flies up and fades. */
  flash(clip: Troop) {
    const spot = this.ground.toScene(clip.col, clip.row, 1);
    if (!spot) return;
    const flash = this.ground.add("Flash", { col: clip.col, row: clip.row, high: 1 });
    this.effects.push({ clip: flash, x: spot[0], y: spot[1], left: 8 });
  }

  /** A number over a clip that shows the harm, flying up and fading. */
  number(clip: Troop, harm: number) {
    const spot = this.ground.toScene(clip.col, clip.row, 1);
    if (!spot) return;
    const num = this.ground.add("Number", { col: clip.col, row: clip.row, high: 1, set: { value: String(harm) } });
    this.effects.push({ clip: num, x: spot[0], y: spot[1], left: LIFE });
  }

  /** Moves the things that fly or flash, and takes them away when they are done. */
  fly() {
    const kept: typeof this.effects = [];
    for (const effect of this.effects) {
      effect.left -= 1;
      if (effect.left <= 0) {
        effect.clip.remove();
        continue;
      }
      // A number rises and fades; a flash only fades.
      const part = effect.left / LIFE;
      effect.clip.y = effect.y - (LIFE - effect.left) * (RISE / LIFE);
      effect.clip.alpha = part;
      kept.push(effect);
    }
    this.effects = kept;
  }

  /** A health bar over each soldier, its width by the health left. */
  bars() {
    for (const clip of this.troops) {
      const bar = this.barOf(clip.name);
      const soldier = this.battle.soldiers.find((s) => s.id === clip.name);
      if (!bar || !soldier) continue;
      if (soldier.health <= 0) {
        bar.alpha = 0;
        continue;
      }
      const spot = this.ground.toScene(soldier.col, soldier.row, 2);
      if (!spot) continue;
      bar.alpha = 1;
      bar.x = spot[0] - 20;
      bar.y = spot[1] - 16;
      bar.w = Math.max(2, Math.round((40 * soldier.health) / HEALTH));
    }
  }

  /** The health bar that belongs to a soldier, by its name on the map. */
  barOf(name: string): Troop | undefined {
    const bar: Record<string, string> = { "ally-1": "barAlly1", "ally-2": "barAlly2", "enemy-1": "barEnemy1", "enemy-2": "barEnemy2" };
    const who = bar[name];
    return who ? this[who] : undefined;
  }

  /** The words: whose turn it is, or who won. */
  word() {
    if (this.battle.winner === null) {
      this.message = this.battle.side === "ally" ? "Your turn" : "Enemy turn";
      this.endText = "";
      this.againButton.alpha = 0;
      this.endTurnButton.off = false;
      this.endTurnButton.alpha = this.battle.side === "ally" ? 1 : 0.4;
    } else {
      this.message = "";
      this.endText = winner(this.battle) === "ally" ? "You won" : "You lost";
      this.againButton.alpha = 1;
      this.endTurnButton.off = true;
      this.endTurnButton.alpha = 0;
    }
  }

  /** Says whether the battle is over, and shows it when it is. */
  over() {
    if (this.battle.winner !== null) this.word();
  }

  /** Ends the player's turn and lets the enemy act. */
  endTurn() {
    if (this.battle.winner !== null || this.battle.side !== "ally") return;
    this.clear();
    endTheTurn(this.battle);
    this.over();
  }

  /** Begins the battle again, with every soldier where it began. */
  again() {
    this.clear();
    this.effects = [];
    this.battle = begin("battle", this.seeds);
    this.sync();
    this.built = true;
    this.word();
  }
}