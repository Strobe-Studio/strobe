// The battle rules: hits, damage and turns. It knows no clip and no scene, and it does not read the
// map or the guns itself; they come in as arguments, so a rule test can run in Node too. A soldier may
// walk once and shoot once in a turn, and a soldier behind a wall cannot be hit.

/** How many cells a soldier walks in one turn. */
export const PACE = 3;

/** Which side a soldier is on. */
export type Side = "ally" | "enemy";

/** One gun, as a row of data/guns.csv. */
export type Gun = { range: number; damage: number; chance: number; shots: number };

/** All the guns, by their name. */
export type Guns = Record<string, Gun>;

/** A soldier of a battle. */
export type Soldier = {
  id: string;
  side: Side;
  col: number;
  row: number;
  health: number;
  gun: string;
  /** Whether it has walked this turn. */
  moved: boolean;
  /** Whether it has shot this turn. */
  shot: boolean;
};

/** The state of a battle: one plain object, and nothing of a clip in it. */
export type Battle = {
  /** The name of the map the battle is on. */
  map: string;
  /** Whole turns done. A turn is one side acting, so a round of both sides is two turns. */
  turn: number;
  /** Whose turn it is. */
  side: Side;
  /** The side that won, or null while the battle goes or it is a draw. */
  winner: Side | null;
  soldiers: Soldier[];
};

/** The parts of the map code (plan 572) the rules use. A scene's ground and a test's own map both answer it. */
export type GameMap = {
  is(column: string, col: number, row: number): boolean;
  sees(from: [number, number], to: [number, number]): boolean;
  path(from: [number, number], to: [number, number], options?: { avoid?: [number, number][]; most?: number }): [number, number][] | null;
};

/** The health every soldier begins with. */
export const HEALTH = 10;

/** After so many turns the battle is called: the side with more health in all wins, or a draw. */
export const MOST = 40;

/** What a soldier is told to begin a battle. */
export type Seed = { id: string; side: Side; col: number; row: number; gun: string };

/** Begins a battle: every soldier at full health, the ally side first. */
export function begin(map: string, soldiers: Seed[]): Battle {
  return {
    map,
    turn: 0,
    side: "ally",
    winner: null,
    soldiers: soldiers.map((s) => ({ ...s, health: HEALTH, moved: false, shot: false })),
  };
}

/** The side against one. */
export function foeOf(side: Side): Side {
  return side === "ally" ? "enemy" : "ally";
}

/** The living soldiers of one side, in the order they were put in. */
export function living(b: Battle, side: Side): Soldier[] {
  return b.soldiers.filter((s) => s.side === side && s.health > 0);
}

/** The living soldier standing on a cell, if there is one. */
export function at(b: Battle, col: number, row: number): Soldier | undefined {
  return b.soldiers.find((s) => s.health > 0 && s.col === col && s.row === row);
}

/** Which side won, or null while the battle goes or it is a draw. */
export function winner(b: Battle): Side | null {
  const ally = living(b, "ally").length, enemy = living(b, "enemy").length;
  if (enemy === 0 && ally === 0) return null;
  if (enemy === 0) return "ally";
  if (ally === 0) return "enemy";
  if (b.turn >= MOST) {
    const blood = (side: Side) => living(b, side).reduce((n, s) => n + s.health, 0);
    return blood("ally") === blood("enemy") ? null : blood("ally") > blood("enemy") ? "ally" : "enemy";
  }
  return null;
}

/** What one shot did. */
export type Shot = { shooter: Soldier; target: Soldier; hit: boolean; damage: number };

/**
 * One soldier shoots at a foe. It must not have shot this turn, its gun must be there and fire, and a foe must
 * be within the gun's range and in sight with nobody in the way; then each shot of the gun is rolled on its own.
 * Gives what happened, or null when it may not shoot. The nearest foe in range and sight is the target; the
 * first of equal distance on a tie.
 */
export function shoot(b: Battle, m: GameMap, guns: Guns, s: Soldier, roll: () => number): Shot | null {
  if (b.winner !== null || s.shot || s.health <= 0) return null;
  const gun = guns[s.gun];
  if (!gun || gun.shots < 1 || gun.range < 1) return null;
  const from: [number, number] = [s.col, s.row];
  let target: Soldier | undefined, best = Infinity;
  for (const f of living(b, foeOf(s.side))) {
    const to: [number, number] = [f.col, f.row];
    const far = Math.hypot(to[0] - from[0], to[1] - from[1]);
    if (far <= gun.range && far < best && m.sees(from, to)) { best = far; target = f; }
  }
  if (!target) return null;
  s.shot = true;
  let hurt = 0;
  for (let i = 0; i < gun.shots; i++) if (roll() < gun.chance / 100) hurt += gun.damage;
  hurt = Math.min(hurt, target.health);
  target.health -= hurt;
  return { shooter: s, target, hit: hurt > 0, damage: hurt };
}

/**
 * Walks a soldier along cells — the cells of a way, not counting where it stands — as far as it can without
 * sharing a cell with another soldier, and no more than `PACE` cells. It must not have walked this turn.
 * Gives how many cells it moved.
 */
export function walk(b: Battle, m: GameMap, s: Soldier, cells: [number, number][]): number {
  if (b.winner !== null || s.moved || s.health <= 0) return 0;
  let moved = 0;
  for (const [col, row] of cells) {
    if (moved >= PACE || at(b, col, row)) break;
    s.col = col;
    s.row = row;
    moved += 1;
  }
  if (moved > 0) s.moved = true;
  return moved;
}

/** Ends the turn that is going: the next side acts, and after both sides a whole turn passes. Flags are
 * cleared so every soldier may walk and shoot once more, and the winner is looked for. */
export function endTurn(b: Battle): void {
  b.winner = winner(b);
  if (b.winner !== null) return;
  b.side = foeOf(b.side);
  if (b.side === "ally") b.turn += 1;
  for (const s of b.soldiers) { s.moved = false; s.shot = false; }
}