// The running game. This is the only file that talks to the engine about it; its tab is in play.tsx.
import { batch, signal, untracked } from "nsh";
import { Application } from "nsh/desktop";
import { Studio } from "strobe-native";

/** A place in a file, and what is wrong there. The line is 0 when it is not known. */
export type Place = { path: string; line: number; column: number; says: string };
/** What the code wrote, and how often. */
export type Line = Place & { kind: "log" | "warn" | "error"; count: number };
export type Game = {
  on: boolean; paused: boolean; scene: string; step: number;
  /** The part of a step's time that stepping and painting take. */
  used: number;
  /** What went wrong last, beside the code. */
  trouble: string | null;
  /** What keeps it from starting. */
  wrong: Place[];
  /** The mistake in the code that it stands at. */
  error: Place | null;
  /** How many of its sounds play now. */
  voices: number;
};
const NONE: Game = { on: false, paused: false, scene: "", step: 0, used: 0, trouble: null, wrong: [], error: null, voices: 0 };
export const game = signal<Game>(NONE);
/** The text of the line with the mistake. */
export const badLine = signal("");
/** The console, the oldest first. Lines that are equal are one. */
export const lines = signal<Line[]>([]);
const MOST_LINES = 1000;
/** What stands open over the footer. The console opens itself for the first line, unless it was closed by hand. */
export const below = signal<"console" | "problems" | null>(null);
let folded = false;
/** Whether the keys go to the game. */
export const gameKeys = signal(false);
/** Goes up when the game should have the keys: when it starts and when it goes on. */
export const wantsKeys = signal(0);

const LOOK_EVERY = 100;
/** Whether the tab can be seen. */
let seen = false;
/** Whether the user paused it. Out of view it stands still too, and goes on by itself when it is back. */
let held = false;
let timer: ReturnType<typeof setInterval> | undefined;

/** Asks how the game is. It tells each line of the console once, so nobody else may ask. */
export const look = () => untracked(() => {
  const { lines: fresh, ...now } = JSON.parse(Studio.gameState()) as Game & { lines: Line[] };
  const was = game().error;
  batch(() => {
    if (now.error && JSON.stringify(now.error) !== JSON.stringify(was)) badLine.set(lineOf(now.error));
    game.set(now);
    if (fresh.length) write(fresh);
  });
  // It ended by itself, because it could not start.
  if (!now.on) clearInterval(timer);
});

function lineOf(at: Place): string {
  if (!at.line) return "";
  try {
    return (JSON.parse(Studio.read(at.path)) as { text: string }).text.split("\n")[at.line - 1]?.trim() ?? "";
  } catch {
    return "";
  }
}

const same = (l: Line) => JSON.stringify([l.kind, l.path, l.line, l.column, l.says]);
function write(fresh: Line[]) {
  const all = new Map(lines().map((l) => [same(l), l]));
  for (const l of fresh) all.set(same(l), { ...l, count: l.count + (all.get(same(l))?.count ?? 0) });
  if (!lines().length && !folded && !below()) below.set("console");
  lines.set([...all.values()].slice(-MOST_LINES));
}
/** Opens it, or closes it when it is open. */
export function showBelow(what: "console" | "problems") {
  folded = below() === "console";
  below.set(below() === what ? null : what);
}
export const clearConsole = () => lines.set([]);

/** What the mouse, its wheel, a finger or a key did, for the game's next step. src/lib.rs of strobe-native says how it is written. */
export const input = (what: { do: "pointer" | "wheel" | "key" | "leave"; [key: string]: unknown }) => Studio.gameInput(JSON.stringify(what));

function act(what: "stop" | "pause" | "go" | "step" | "restart" | "skip") {
  Studio.gameDo(JSON.stringify({ do: what }));
  look();
}

/** Goes on or stands still, as it should now, and is asked about only while it can be seen. */
function follow() {
  clearInterval(timer);
  if (!untracked(game).on) return;
  act(seen && !held ? "go" : "pause");
  if (seen) timer = setInterval(look, LOOK_EVERY);
}

/** What every start has in common. */
function begin() {
  held = false;
  clearConsole();
  folded = false;
  wantsKeys.update((n) => n + 1);
}

/** Starts a scene as a game, in place of the one that runs. When it cannot start, the tab says why. */
export function startGame(scene: string) {
  begin();
  try {
    Studio.gameStart(scene);
    look();
  } catch (e) {
    game.set({ ...NONE, scene, trouble: e instanceof Error ? e.message : String(e) });
  }
  follow();
}
export function restartGame() {
  if (!game().on) return startGame(game().scene);
  begin();
  act("restart");
  follow();
}
export function endGame() {
  act("stop");
  follow();
}
/** Goes on behind the mistake it stands at. The same place says nothing from then on. */
export function skipMistake() {
  held = false;
  act("skip");
  follow();
  wantsKeys.update((n) => n + 1);
}
export function pauseGame(on: boolean) {
  held = on;
  if (!on) wantsKeys.update((n) => n + 1);
  follow();
}
export function stepGame() {
  held = true;
  act("step");
}
/** Whether games have saved something in this project. */
export const hasSaves = () => Studio.hasSaves();
export const forgetSaves = () => Studio.forgetSaves();
/** Says whether the tab can be seen. */
export function inView(on: boolean) {
  if (on === seen) return;
  seen = on;
  follow();
}

// Its thread is gone before the program ends.
Application.on("quit", () => Studio.gameDo('{"do":"stop"}'));
