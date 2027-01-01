// The maps that are open: what the engine says about each, and asking it for another look. How a map is drawn, moved and
// read is the engine's: crates/strobe-core/src/look.rs.
import { batch, computed, signal } from "nsh";
import { Studio } from "strobe-native";
import { attempt, cellsOf, infoOf, project, refreshFiles, saveText, textOf } from "./studio";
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
  // The editor of this map, if it is open, follows the pointer too, so its overlay is drawn where the pointer is.
  if (at) syncEditorPointer(at.path, at.x, at.y);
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
  // The editor of this map, if it is open, draws in the same room, so picking and drawing agree with the view.
  if (editorOf(path)) editMap(path, { do: "room", w, h, ratio });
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
  // The editors of the maps that are open, read again so a change from outside is seen and a conflict with work
  // unsaved is shown. An editor whose tab is gone is left to the page's cleanup to close.
  for (const path of Object.keys(editorStates())) {
    if (open.has(path)) readEditor(path);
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

// ---- the map editor ----
// What 930's state sends and the page draws with: the tool, the tile in hand, the layer drawn on, the selection, the
// cell under the pointer and what may be done next. It stays in the engine; only this little crosses, never rows.

/** A tool of the map editor, as the engine names it. See Tool in maps.rs of strobe-core. */
export type MapTool = "pencil" | "box" | "line" | "fill" | "eraser" | "pick" | "select" | "height" | "stamp" | "object" | "pan";
/** One layer of the map being edited, the front one first. */
export type EditorLayer = { id: string; name: string; hidden: boolean; locked: boolean; count: number };
/** The cell under the pointer while editing: where it is, how high, the tiles standing in it, the objects over it. */
export type EditorCell = { column: number; row: number; height: number; tiles: { layer: string; tile: string }[]; objects: string[] };
export type EditorState = {
  path: string; name: string; size: [number, number]; tiles: string; view: { kind: string; size: [number, number]; up: number };
  /** The front one first. */ layers: EditorLayer[]; layer: string | null;
  tool: string; tile: string | null;
  /** Whether a stamp is in hand, for the commands that copy, paste and turn it. */
  hand: boolean;
  selection: { from: [number, number]; to: [number, number] } | null;
  pointer: EditorCell | null;
  canUndo: boolean; canRedo: boolean; dirty: boolean; conflict: boolean; revision: number;
  zoom: number; middle: [number, number]; room: [number, number]; grid: boolean; overlay: string | null;
};
const editorStates = signal<Record<string, EditorState>>({}, { equals: alike });
export const editorOf = (path: string): EditorState | undefined => editorStates()[path];

function takeEditor(told: string | null | undefined): EditorState | undefined {
  if (!told) return undefined;
  const s = JSON.parse(told) as EditorState;
  batch(() => {
    editorStates.update((all) => ({ ...all, [s.path]: s }));
    mapRevision.update((n) => n + 1);
  });
  return s;
}

/** Opens the editor of a map and reads its state. */
export const openEditor = (path: string) => attempt(() => takeEditor(Studio.mapEditOpen(path)));
/** Reads the state of the editor of a map, opening it if it is not. */
export const readEditor = (path: string) => attempt(() => takeEditor(Studio.mapEditState(path)));
/** Runs one command of the editor. See MapCommand in maps.rs of strobe-core. */
export const editMap = (path: string, command: Record<string, unknown>) => attempt(() => takeEditor(Studio.mapEditDo(path, JSON.stringify(command))));
/** Saves the stamp in hand as a stamp of its own, under levels/stamps, by a slug of the name. True when it worked. */
export function saveStamp(name: string): boolean {
  const path = mapInFront();
  if (!path) return false;
  const ok = !!editMap(path, { do: "save_stamp", name });
  if (ok) refreshFiles();
  return ok;
}
/** The stamps that are saved, by their path, for the panel that shows them after the tiles. */
export const stamps = computed(() => (project()?.files ?? []).filter((f) => f.path.startsWith("levels/stamps/") && f.path.endsWith(".stamp.yaml")).map((f) => f.path));
/** The state the editor of a map now has, for the tests that drive it through the door. */
export const editorTake = takeEditor;
/** Keeps the editor's pointer where the viewer's is, so the overlay is drawn under the pointer. Does nothing when the
 * editor of this map is not open. The room is the one the view is shown in, so picking and drawing agree. */
function syncEditorPointer(path: string, x: number, y: number) {
  const e = editorOf(path);
  if (!e) return;
  const room = rooms[path];
  editMap(path, { do: "pointer", phase: "hover", x, y, w: room?.w ?? e.room[0], h: room?.h ?? e.room[1] });
}
/** Forgets the editor of a map. */
export const closeEditor = (path: string) => {
  attempt(() => Studio.mapEditClose(path));
  editorStates.update((all) => Object.fromEntries(Object.entries(all).filter(([p]) => p !== path)));
};

/** Saves the map in front, if there is one. A map that changed outside is left to its prompt (933). */
export function saveEditors() {
  const path = mapInFront();
  if (path) editMap(path, { do: "save" });
}

// ---- the tiles of a tile set ----
// The window reads the same CSV the engine reads, so a tile's picture, letter and columns are the ones the map is drawn
// with. A set is read once; a set that changes on disk is read again when its map is opened again.

/** One tile of a tile set, as its table row says. */
export type TileInfo = {
  name: string; /** The letter it is drawn with when it has no picture. */ letter: string;
  /** The picture or clip it shows, as the table says, and its full path when it is a picture. */ show: string; picture: string | null;
  /** How many cells it covers, columns by rows. */ covers: [number, number]; /** How many steps tall it is. */ high: number;
  /** Every column of its row that has a value, in the table's order. */ columns: [string, string][];
};
const tileTables = new Map<string, TileInfo[]>();
/** The tiles of a tile set, read from its CSV. Empty when the set cannot be read or has no tiles. */
export function tilesOf(tileset: string): TileInfo[] {
  const held = tileTables.get(tileset);
  if (held) return held;
  const told = attempt(() => JSON.parse(Studio.read(tileset)) as { text: string; stamp: string } | null);
  const cells = told ? attempt(() => cellsOf(told.text)) ?? [] : [];
  const out: TileInfo[] = [];
  if (cells.length > 1) {
    const head = cells[0].map((h) => h.trim());
    const at = (name: string) => head.indexOf(name);
    const [iName, iLetter, iShow, iCovers, iHigh] = [at("tile"), at("letter"), at("show"), at("covers"), at("high")];
    for (const row of cells.slice(1)) {
      const name = (row[iName] ?? "").trim();
      if (!name) continue;
      const wide = (iCovers >= 0 ? row[iCovers] ?? "" : "").trim();
      const [a, b] = wide.split(/[xX×]/);
      const covers: [number, number] = a && b ? [Number(a) || 1, Number(b) || 1] : [1, 1];
      const show = (iShow >= 0 ? row[iShow] ?? "" : "").trim();
      out.push({
        name,
        letter: (iLetter >= 0 ? row[iLetter] ?? "" : "").trim(),
        show,
        picture: pictureOf(show),
        covers,
        high: Number((iHigh >= 0 ? row[iHigh] ?? "" : "").trim()) || 0,
        columns: head.map((h, i) => [h, (row[i] ?? "").trim()] as [string, string]).filter(([, v]) => v !== ""),
      });
    }
  }
  tileTables.set(tileset, out);
  return out;
}
/** The full path of a tile's picture, or null when it shows a clip or nothing Strobe can draw as a picture. */
function pictureOf(show: string): string | null {
  if (!show || !/\.(svg|png|jpg|jpeg|gif|webp|bmp)$/i.test(show)) return null;
  return infoOf(show)?.full ?? null;
}
/** The picture of a tile as a file:// URL, for an image. */
export const pictureUrl = (tile: TileInfo) => (tile.picture ? `file://${tile.picture.split("/").map(encodeURIComponent).join("/")}` : null);
