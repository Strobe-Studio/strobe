// The running game. This is the only file that talks to the engine about it; its tab is in play.tsx.
import { signal, untracked } from "nsh";
import { Application } from "nsh/desktop";
import { Studio } from "strobe-native";

export type Game = {
  on: boolean; paused: boolean; scene: string; step: number;
  /** The part of a step's time that stepping and painting take. */
  used: number;
  /** What went wrong last. */
  trouble: string | null;
};
export const game = signal<Game>({ on: false, paused: false, scene: "", step: 0, used: 0, trouble: null });

const LOOK_EVERY = 100;
/** Whether the tab can be seen. */
let seen = false;
/** Whether the user paused it. Out of view it stands still too, and goes on by itself when it is back. */
let held = false;
let timer: ReturnType<typeof setInterval> | undefined;

const look = () => game.set(JSON.parse(Studio.gameState()) as Game);
function act(what: "stop" | "pause" | "go" | "step" | "restart") {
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

/** Starts a scene as a game, in place of the one that runs. When it cannot start, the tab says why. */
export function startGame(scene: string) {
  held = false;
  try {
    Studio.gameStart(scene);
    look();
  } catch (e) {
    game.set({ on: false, paused: false, scene, step: 0, used: 0, trouble: e instanceof Error ? e.message : String(e) });
  }
  follow();
}
export function restartGame() {
  if (!game().on) return startGame(game().scene);
  held = false;
  act("restart");
  follow();
}
export function endGame() {
  act("stop");
  follow();
}
export function pauseGame(on: boolean) {
  held = on;
  follow();
}
export function stepGame() {
  held = true;
  act("step");
}
/** Says whether the tab can be seen. */
export function inView(on: boolean) {
  if (on === seen) return;
  seen = on;
  follow();
}

// Its thread is gone before the program ends.
Application.on("quit", () => Studio.gameDo('{"do":"stop"}'));
