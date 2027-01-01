// The person's notes: what is pinned to what is open, and the box in which one is written and read. The files belong to the
// engine (crates/strobe-core/src/pins.rs), and src/notes.tsx draws all of it.
import { batch, computed, effect, type Point, signal, untracked } from "nsh";
import { chosenNow, type Stretch, wordsAt } from "./point";
import { addNote, doneNote, findNotes, isDrawing, type Note, notes, playing, run, saveScene, saveText, sayNote, scene, textOf } from "./studio";
import { inFront, isFile, kindOf, open, openAt } from "./tabs";

/** A part of the window, in its points. */
export type Rect = { x: number; y: number; width: number; height: number };
/** Where something is in the window now. Nothing while it cannot be seen. */
export type Where = () => Promise<Rect | null>;
/** What a new note is about: words of an open text, frames, an area, cells of a map, or nothing for the whole file. */
type Target = { from: Stretch["from"]; to: Stretch["to"] } | { frame: number; to?: number; layer?: string } | { frame: number; area: [number, number, number, number] } | { cells: [number, number, number, number] } | null;

/** Those that still have a mark. */
export const standing = computed(() => notes().filter((n) => n.state !== "done"));
export const standingOn = (path: string) => standing().filter((n) => n.path === path);

// ---- where the words are ----

const places = new Map<string, { text: string; all: Note[]; found: Record<string, Stretch | null> }>();
/** Where the words of a text's notes are in it now, also in what is not saved yet. */
export function wordsOf(path: string): Record<string, Stretch | null> {
  const text = textOf(path)?.text();
  const all = notes();
  if (text === undefined || !standingOn(path).some((n) => n.on?.text !== undefined)) return {};
  const was = places.get(path);
  if (was?.text === text && was.all === all) return was.found;
  const found = findNotes(path, text);
  places.set(path, { text, all, found });
  return found;
}
/** The places to mark in a text, the oldest note first. */
export const marksIn = (path: string) => Object.entries(wordsOf(path)).flatMap(([id, at]) => (at ? [{ id, at }] : []));
const before = (a: Stretch["from"], b: Stretch["from"]) => a.line < b.line || (a.line === b.line && a.column < b.column);

/** Notes that have no place to show in the page: on the whole file, on what is gone, and on what the window cannot mark yet. */
export function atTheTop(path: string): Note[] {
  const words = wordsOf(path);
  const drawn = isDrawing(kindOf(path));
  return standingOn(path).filter((n) => {
    if (n.on?.text !== undefined) return textOf(path) ? !words[n.id] : n.gone;
    return n.on?.frame === undefined || !drawn || n.gone;
  });
}
export const isGoneNote = (n: Note) => (n.on?.text !== undefined && textOf(n.path) ? !wordsOf(n.path)[n.id] : n.gone);

// ---- the box ----

/** The notes at one place, or a new one. place says it in a few words, and front and frame what was in view with it. */
export type Box = { path: string; ids: string[]; at: number; fresh: Target; place: string; where: Where; front: string | null; frame: number | null };
export const box = signal<Box | null>(null);
/** Where the box stands beside. */
export const beside = signal<Rect | null>(null);
/** What was typed and not saved, until the app closes. */
const drafts = new Map<string, string>();
const keyOfDraft = (b: Box) => b.ids[b.at] ?? JSON.stringify([b.path, b.fresh]);
export const draft = () => (box() ? (drafts.get(keyOfDraft(box()!)) ?? "") : "");
export const keepDraft = (text: string) => void (untracked(box) && drafts.set(keyOfDraft(untracked(box)!), text));

/** The scene that the page in front shows. */
const drawnNow = () => (scene() && scene()!.path === inFront() ? scene()! : null);

async function show(b: Omit<Box, "front" | "frame">) {
  const rect = await b.where().catch(() => null);
  batch(() => {
    beside.set(rect);
    box.set({ ...b, front: inFront(), frame: drawnNow()?.frame ?? null });
  });
}
export const closeBox = () => box.set(null);
/** The page moved under the box, which goes with it. */
export async function follow() {
  const b = box();
  const rect = b && (await b.where().catch(() => null));
  if (rect && box() === b) beside.set(rect);
}
effect(() => {
  // Another page or another frame is in view: what it is about is not there any more. Later, because it changes a signal itself.
  const [b, front, frame] = [box(), inFront(), drawnNow()?.frame ?? null];
  if (b && (b.front !== front || b.frame !== frame || playing())) setTimeout(() => box() === b && closeBox());
});

const short = (n: Note) => n.place.slice(n.path.length).replace(/^[:,]\s*/, "").replace(/: ".*$/s, "") || "The whole file";
/** What stands at the top of the box. */
export function placeOf(b: Box): string {
  const n = noteIn(b);
  if (!n) return b.place;
  const place = isGoneNote(n) ? (n.on?.text !== undefined ? "The words are gone" : "The place is gone") : short(n);
  return place.replace(/^./, (c) => c.toUpperCase());
}
export const noteIn = (b: Box) => notes().find((n) => n.id === b.ids[b.at]) ?? null;
/** Turns to another of the notes at this place. */
export const turn = (by: number) => box.update((b) => b && { ...b, at: (b.at + by + b.ids.length) % b.ids.length });

/** Shows notes that are there, all at one place. */
export function showNotes(path: string, ids: string[], where: Where) {
  if (ids.length) void show({ path, ids, at: 0, fresh: null, place: "", where });
}

/** Saves what was typed. True when it went. */
export function saveBox(text: string): boolean {
  const b = box();
  if (!b || !text.trim()) return false;
  const id = b.ids[b.at];
  // The engine and other programs know only what is in the file.
  const t = textOf(b.path);
  if (t) saveText(t);
  if (scene()?.path === b.path) saveScene();
  const on = b.fresh && "from" in b.fresh ? { doc: t?.text() ?? "", from: b.fresh.from, to: b.fresh.to } : b.fresh;
  if (!(id ? sayNote(id, text) : addNote(b.path, on, text))) return false;
  drafts.delete(keyOfDraft(b));
  closeBox();
  return true;
}
/** Takes the mark away. The file of the note stays. */
export function finish() {
  const b = box();
  const id = b?.ids[b.at];
  if (!b || !id || !doneNote(id)) return;
  const ids = b.ids.filter((x) => x !== id);
  if (ids.length) box.set({ ...b, ids, at: Math.min(b.at, ids.length - 1) });
  else closeBox();
}

// ---- what is on the page ----

/** How a text says where some of its words are, by its path. */
const texts = new Map<string, (at: Stretch) => Promise<Rect | null>>();
export function holdText(path: string, where: ((at: Stretch) => Promise<Rect | null>) | null) {
  if (where) texts.set(path, where);
  else texts.delete(path);
}
/** The same for the frames of the timeline and an area of the stage. Those that are not built say nothing. */
export const views: { frames: ((from: number, to: number) => Promise<Rect | null>) | null; area: ((area: number[]) => Promise<Rect | null>) | null } = { frames: null, area: null };
/** The pages of files, for what is about all of one: the box stands at their edge then. */
export const pages = new Map<string, Where>();
const wherePage = (path: string): Where => async () => (await pages.get(path)?.()) ?? null;
const whereWords = (path: string, at: () => Stretch | null): Where => async () => (at() ? ((await texts.get(path)?.(at()!)) ?? null) : null);
const whereFrames = (from: number, to: number): Where => async () => (await views.frames?.(from, to)) ?? null;
const whereArea = (area: number[]): Where => async () => (await views.area?.(area)) ?? null;

/** Shows the notes on the words at this place of a text. False when there are none. */
export function showAt(path: string, at: Stretch["from"]): boolean {
  const here = marksIn(path).filter(({ at: { from, to } }) => !before(at, from) && !before(to, at));
  if (here.length) showNotes(path, here.map((m) => m.id), whereWords(path, () => wordsOf(path)[here[0].id] ?? null));
  return !!here.length;
}
/** Goes to the frame of some notes and shows them. */
export function showFrame(path: string, all: Note[]) {
  const [on, area] = [all[0].on!, all[0].on!.area];
  if (scene()?.path === path && scene()!.frame !== on.frame) run({ do: "set_frame", frame: on.frame });
  showNotes(path, all.map((n) => n.id), area ? whereArea(area) : whereFrames(on.frame!, on.to ?? on.frame!));
}
/** Goes to where a note is, and shows it there. */
export function goToNote(n: Note) {
  if (isFile(n.path)) open(n.path);
  if (n.on?.text !== undefined && wordsOf(n.path)[n.id]) {
    const at = wordsOf(n.path)[n.id]!;
    openAt(n.path, at.from.line + 1, at.from.column + 1);
    reveal.set({ path: n.path, line: at.from.line });
    // When the page is there and has come to the line.
    return void setTimeout(() => showNotes(n.path, [n.id], whereWords(n.path, () => wordsOf(n.path)[n.id] ?? null)), 250);
  }
  if (n.on?.frame !== undefined && !n.gone && scene()?.path === n.path) return void setTimeout(() => showFrame(n.path, [n]), 100);
  setTimeout(() => showNotes(n.path, [n.id], wherePage(n.path)), 100);
}
/** A line that the Markdown page should show, until it does. */
export const reveal = signal<{ path: string; line: number } | null>(null);

// ---- a new one ----

/** Whether there is something in front that a note can be about. */
export const canNote = () => !!inFront() && isFile(inFront()!);
export function noteOnFile(path: string, where: Where = wherePage(path)) {
  void show({ path, ids: [], at: 0, fresh: null, place: "The whole file", where });
}
export function noteOnArea(path: string, frame: number, area: [number, number, number, number]) {
  void show({ path, ids: [], at: 0, fresh: { frame, area }, place: `An area of frame ${frame}`, where: whereArea(area) });
}
/** A note about the cells of a map, as [x, y, w, h] in cells. */
export function noteOnCells(path: string, cells: [number, number, number, number]) {
  void show({ path, ids: [], at: 0, fresh: { cells }, place: "An area of the map", where: wherePage(path) });
}
/** On what is meant now: the selected words, the chosen frames, the frame in view, or the whole file. */
export function noteHere() {
  const path = inFront();
  if (!path || !canNote()) return;
  const words = wordsAt(path);
  if (words) {
    const lines = words.to.column === 0 && words.to.line > words.from.line ? words.to.line : words.to.line + 1;
    const place = lines === words.from.line + 1 ? `Line ${lines}` : `Lines ${words.from.line + 1} to ${lines}`;
    return void show({ path, ids: [], at: 0, fresh: { from: words.from, to: words.to }, place, where: whereWords(path, () => words) });
  }
  const s = drawnNow();
  if (!s) return noteOnFile(path);
  const c = chosenNow();
  const [from, to] = c?.is === "frames" ? [c.from, c.to] : [s.frame, s.frame];
  const layer = c?.is === "frames" ? c.layer : undefined;
  const name = layer && s.layers.find((l) => l.id === layer)?.name;
  const place = `${from === to ? `Frame ${from}` : `Frames ${from} to ${to}`}${name ? `, layer ${name}` : ""}`;
  void show({ path, ids: [], at: 0, fresh: { frame: from, ...(to > from ? { to } : {}), ...(layer ? { layer } : {}) }, place, where: whereFrames(from, to) });
}

// ---- an area, with C held ----

/** C is held: dragging on the stage draws the area of a note. */
export const holdingC = signal(false);

/** Beside what it is about, in a window of this size, and over it only when there is no room at all. */
export function standBeside(at: Rect | null, size: { width: number; height: number }, room: { width: number; height: number }): Point {
  const [GAP, EDGE] = [10, 8];
  const fit = (n: number, long: number, all: number) => Math.max(EDGE, Math.min(n, all - long - EDGE));
  const [w, h] = [size.width, size.height];
  if (!at) return { x: fit((room.width - w) / 2, w, room.width), y: fit(96, h, room.height) };
  const [x, y] = [fit(at.x, w, room.width), fit(at.y, h, room.height)];
  const ways = [
    { x: at.x + at.width + GAP, y, fits: at.x + at.width + GAP + w + EDGE <= room.width },
    { x: at.x - GAP - w, y, fits: at.x - GAP - w >= EDGE },
    { x, y: at.y + at.height + GAP, fits: at.y + at.height + GAP + h + EDGE <= room.height },
    { x, y: at.y - GAP - h, fits: at.y - GAP - h >= EDGE },
  ];
  const good = ways.find((o) => o.fits);
  if (good) return { x: good.x, y: good.y };
  // Where it covers the least.
  const over = (p: Point) => Math.max(0, Math.min(p.x + w, at.x + at.width) - Math.max(p.x, at.x)) * Math.max(0, Math.min(p.y + h, at.y + at.height) - Math.max(p.y, at.y));
  return ways.map((o) => ({ x: fit(o.x, w, room.width), y: fit(o.y, h, room.height) })).sort((a, b) => over(a) - over(b))[0];
}

