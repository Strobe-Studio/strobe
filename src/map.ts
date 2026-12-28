// The maps that are open: what the engine says about each, and asking it for another look. How a map is drawn, moved and
// read is the engine's: crates/strobe-core/src/look.rs.
import { batch, computed, signal } from "nsh";
import { Studio } from "strobe-native";
import { attempt, project, saveText, textOf } from "./studio";
import { goal, inFront, kindOf, panes } from "./tabs";

export type MapLayer = { id: string; name: string; on: boolean };
export type MapState = {
  path: string; name: string; size: [number, number]; view: "isometric" | "square"; /** The front one first. */ layers: MapLayer[]; objects: boolean;
  /** What can be shown over it, and what is. */ columns: string[]; column: string | null; heights: boolean;
  /** While one asks where to walk: the cell that was pressed, and how many can be reached from it. */ from: { cell: [number, number] | null; count: number } | null;
  /** What the colors mean, and how many words more there are. */ words: { word: string; color: string }[]; more: number;
  zoom: number; /** Why it cannot be read. */ wrong: { line: number; says: string } | null; /** What is wrong with what it needs. */ note: string | null;
};
export type Cell = { column: number; row: number; height: number; tiles: { layer: string; tile: string }[]; objects: string[] };
type Ask =
  | { do: "room"; w: number; h: number; ratio: number } | { do: "zoom"; by: number; x: number; y: number } | { do: "move" | "press"; x: number; y: number }
  | { do: "own" | "whole" | "from" } | { do: "layer"; id: string; on: boolean } | { do: "objects" | "heights"; on: boolean } | { do: "show"; column: string | null };

const alike = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const states = signal<Record<string, MapState>>({}, { equals: alike });
export const mapOf = (path: string): MapState | undefined => states()[path];
/** Goes up when there is something new to draw. */
export const mapRevision = signal(0);
/** The maps that are shown as their text. */
const asText = signal<Record<string, boolean>>({});
export const isMapText = (path: string) => !!asText()[path];

const rooms: Record<string, { w: number; h: number }> = {};
/** The cell under the pointer, and where the pointer is. */
export const under = signal<{ path: string; cell: Cell } | null>(null, { equals: alike });
let pointer: { path: string; x: number; y: number } | null = null;
export function pointAt(at: typeof pointer) {
  pointer = at;
  const cell = at && (attempt(() => JSON.parse(Studio.mapAt(at.path, at.x, at.y))) as Cell | null | undefined);
  under.set(at && cell ? { path: at.path, cell } : null);
}

function take(told: string | null | undefined) {
  if (!told) return;
  const s = JSON.parse(told) as MapState;
  batch(() => {
    states.update((all) => ({ ...all, [s.path]: s }));
    mapRevision.update((n) => n + 1);
    // Another cell may be under the pointer now.
    if (pointer?.path === s.path) pointAt(pointer);
  });
}

export const askMap = (path: string, ask: Ask) => attempt(() => take(Studio.mapDo(path, JSON.stringify(ask))));
/** Shows it as a map, or as its text while it cannot be read. */
export function showMap(path: string) {
  const t = textOf(path);
  // The map is what the file says.
  if (t) saveText(t);
  attempt(() => take(Studio.mapOpen(path)));
  asText.update((all) => ({ ...all, [path]: !!mapOf(path)?.wrong || !mapOf(path) }));
}
export function showMapText(path: string) {
  if (pointer?.path === path) pointAt(null);
  asText.update((all) => ({ ...all, [path]: true }));
}
/** Opens the text where the mistake is. */
export const goToMistake = (path: string) => goal.set({ path, line: mapOf(path)?.wrong?.line ?? 1, column: 1 });

export function roomFor(path: string, w: number, h: number, ratio: number) {
  rooms[path] = { w, h };
  askMap(path, { do: "room", w, h, ratio });
}

/** Shows what others changed in the maps that are open, and forgets those that are closed. */
export function lookAtMaps() {
  const open = new Set(project() ? panes().flatMap((p) => p.tabs) : []);
  for (const path of Object.keys(states())) {
    if (open.has(path)) attempt(() => take(Studio.mapNew(path)));
    else {
      Studio.mapClose(path);
      if (pointer?.path === path) pointAt(null);
      const without = <T>(all: Record<string, T>) => Object.fromEntries(Object.entries(all).filter(([p]) => p !== path));
      batch(() => {
        states.update(without);
        asText.update(without);
      });
    }
  }
}
setInterval(lookAtMaps, 1000);

// ---- the map in front, for the shortcuts and the menu ----

export const mapInFront = computed(() => {
  const path = inFront();
  return path && kindOf(path) === "map" && mapOf(path) && !isMapText(path) ? path : null;
});
const middle = (path: string) => ({ x: (rooms[path]?.w ?? 0) / 2, y: (rooms[path]?.h ?? 0) / 2 });
export const mapCloser = (path: string) => askMap(path, { do: "zoom", by: 1.25, ...middle(path) });
export const mapFurther = (path: string) => askMap(path, { do: "zoom", by: 0.8, ...middle(path) });
/** Ends the asking where to walk. False when nothing was asked. */
export function endFrom(): boolean {
  const path = mapInFront();
  if (!path || !mapOf(path)?.from) return false;
  askMap(path, { do: "show", column: null });
  return true;
}
