// The tabs: what is open, where, and what is in front, and how the window is laid out around them. Both are remembered.
import { batch, computed, effect, linkedSignal, signal, Storage } from "nsh";
import { Application, FileDialog, revealPath, type WindowMode, type WindowPlacement } from "nsh/desktop";
import { layoutPath, type Layout, layouts, lookAtSettings, type Mistake, mistakes, nextMistake, setSetting, setting, wordsOf } from "./settings";
import { endGame, game, inView, restartGame, startGame } from "./game";
import {
  attempt, cancelExport, captionsOn, DRAWING, drawingOf, dropScene, dropText, enter, isDrawing, isGone, isTest, job, keep, keepNow, type Kind, lastScene, looping, lookAtTexts, lookForProblems, lookOutside, make, message, openText, play, playing, project, remembered, saveAll, scene, startupProject, stop, tell, unsaved, unsavedScenes, textOf, useScene, useState,
} from "./studio";

/** One side of the window: its tabs, and the one in front. */
export type Pane = { tabs: string[]; on: string | null };
/** One, or two side by side. A file is open in one of them only. */
export const panes = signal<Pane[]>([{ tabs: [], on: null }]);
/** The pane used last: files open here. */
export const focused = signal(0);
/** How much of the width the left pane has. */
export const ratio = signal(0.5);
export const panelOn = signal(true);
export const panelSide = signal<"right" | "left">("right");
const PANEL = 276;
export const panelWidth = signal(PANEL);
export const fitPanel = (width: number) => Math.min(480, Math.max(200, width));
export const footerOn = signal(true);
/** What the panel shows, or both at once, and then how much of its height Files has. */
export const panelTab = signal<"files" | "properties">("files");
export const panelBoth = signal(false);
export const panelShare = signal(0.45);
/** The folders in the tree the user opened or closed. The others are open unless they hold very many files. */
export const folders = signal<Record<string, boolean>>({});
/** Where the last export went. */
export const exportDir = signal<string | null>(null);
/** Only the page or the stage. */
export const focusMode = signal(false);
export const menuOn = signal(false);
export const finderOn = signal(false);
export const keysOn = signal(false);
/** What is being given a name. */
export const naming = signal<"doc" | "scene" | "layout" | "stamp" | null>(null);

/** The tab of the running game. No file has such a path. */
export const PLAY = "//Play";
/** The tab with the settings. What is no file has a word and a colon before its first /. */
export const PREFERENCES = "strobe:preferences";
/** The tab with the list of notes. */
export const NOTES = "strobe:notes";
/** One of your own settings files, by its name: mine:preferences.yaml. The engine reads and writes them by this name. */
const MINE = "mine:";
export const mineOf = (file: string) => MINE + file;
export const isMine = (key: string) => key.startsWith(MINE);
/** Whether a tab shows a file of the project. */
export const isFile = (key: string) => kinds().has(key) || (key !== PLAY && !/^[^/]*:/.test(key));
/** Whether a tab can come back: it is no file, or its file is still there. The game does not start by itself. */
const isThere = (key: string) => kinds().has(key) || key === PREFERENCES || key === NOTES || isMine(key);

const kinds = computed(() => new Map(project()?.files.map((f) => [f.path, f.kind])));
/** Files of an unknown kind that turned out to be text. */
const asText = signal<string[]>([]);
export const kindOf = (path: string): Kind => (path === PLAY ? "play" : path === PREFERENCES ? "preferences" : path === NOTES ? "notes" : isMine(path) ? "text" : null) ?? (asText().includes(path) ? "text" : null) ?? kinds().get(path) ?? drawingOf(path) ?? (path.endsWith(".md") ? "doc" : "other");
export const isText = (path: string) => ["doc", "text", "code", "table", "map", "tiles"].includes(kindOf(path));
/** A file's name as it is shown: with its extension, except for scenes and clips. */
export const nameOf = (path: string) => (path === PREFERENCES ? "Preferences" : path === NOTES ? "Notes" : isMine(path) ? path.slice(MINE.length) : path.split("/").pop()!.replace(DRAWING, ""));
export const isUnsaved = (path: string) => !!unsavedScenes()[path] || textOf(path)?.saved() === false;

export const inFront = computed(() => panes()[focused()]?.on ?? null);
export const split = computed(() => panes().length > 1);
/** Whether the current scene can be seen. */
export const stageOn = computed(() => {
  const path = scene()?.path;
  return !!path && panes().some((p) => p.on === path);
});
/** The scene Play plays: the one in view, else the one used last, else the first there is. */
export const playable = computed(() => scene()?.path ?? panes().flatMap((p) => p.tabs).find((t) => kindOf(t) === "scene") ?? project()?.files.find((f) => f.kind === "scene")?.path);

/** The scene the game starts from: the one that is open, else the one used last, else the first. */
export const gameScene = computed(() => (lastScene() && kinds().has(lastScene()!) ? lastScene()! : (panes().flatMap((p) => p.tabs).find((t) => kindOf(t) === "scene") ?? project()?.files.find((f) => f.kind === "scene")?.path)));
/** Whether the Play tab can be seen. In focus mode only the pane in use shows. */
const playOn = computed(() => panes().some((p, i) => p.on === PLAY && (!focusMode() || focused() === i)));
effect(() => {
  const on = playOn();
  // Later, because it changes a signal itself.
  setTimeout(() => inView(on));
});

let closed: { path: string; pane: number; at: number }[] = [];
export const canReopen = signal(false);

/** Shows these panes, and gets what is in front of them ready. */
function put(next: Pane[], front = focused()) {
  front = Math.min(front, next.length - 1);
  // A file that cannot be read gets no tab. The message says why.
  const ready = next.map((p) => (p.on && isText(p.on) && !openText(p.on) ? without(p, p.on) : p));
  // One scene is on the stage at a time: the one in the pane used last.
  const scenes = [ready[front], ...ready].map((p) => p.on).filter((t): t is string => !!t && isDrawing(kindOf(t)));
  if (scenes.length && (isDrawing(kindOf(ready[front].on ?? "")) || !scenes.includes(scene()?.path ?? ""))) useScene(scenes[0]);
  batch(() => {
    panes.set(ready);
    focused.set(front);
  });
  if (playing() && !stageOn()) stop();
  // Without a stage there are no properties, and a scene opened later does not bring them back by itself.
  if (!stageOn()) panelTab.set("files");
  remember();
}

function without(p: Pane, path: string): Pane {
  const at = p.tabs.indexOf(path);
  if (at < 0) return p;
  const tabs = p.tabs.filter((t) => t !== path);
  return { tabs, on: p.on === path ? (tabs[at] ?? tabs[at - 1] ?? null) : p.on };
}

/** Brings a file to the front, opening it when it is not. */
export function open(path: string, pane = focused()) {
  const at = panes().findIndex((p) => p.tabs.includes(path));
  if (at >= 0) return put(panes().map((p, i) => (i === at ? { ...p, on: path } : p)), at);
  put(
    panes().map((p, i) => {
      if (i !== pane) return p;
      const after = p.on ? p.tabs.indexOf(p.on) + 1 : p.tabs.length;
      return { tabs: [...p.tabs.slice(0, after), path, ...p.tabs.slice(after)], on: path };
    }),
    pane,
  );
}

/** Where the cursor should go in a text, until its editor has put it there. */
export const goal = signal<{ path: string; line: number; column: number } | null>(null);
/** Opens a file with the cursor at a place. Lines and columns count from 1, and line 0 is only the file. Without a line the
 * cursor goes to its end. */
export function openAt(path: string, line: number | null, column = 1) {
  open(path);
  if (line === null) {
    const rows = textOf(path)?.text().split("\n") ?? [];
    [line, column] = [rows.length, (rows.at(-1)?.length ?? 0) + 1];
  }
  // The Markdown page has no lines.
  if (line && isText(path) && kindOf(path) !== "doc") goal.set({ path, line, column });
}

/** Opens the file with a mistake in the settings, at its line. */
/** The file with the keys is not shown as text. The file manager shows where it lies. */
export const openMistake = (m: Mistake) => (m.path === "keys.yaml" ? void revealPath(m.file).catch(() => tell(`The file manager could not show ${m.file}.`)) : openAt(m.project ? m.path : mineOf(m.path), m.line ?? 0));

/** The part of the Preferences that shows, and what is looked for in all of them. */
export const part = signal("General");
export const wanted = signal("");
/** Goes up when the search field should have the cursor. */
export const wantsSearch = signal(0);
/** The setting whose field should have the cursor instead, until it has it. */
export const wantsField = signal<string | null>(null);
export function openPreferences(at?: string, field?: string) {
  if (at) batch(() => (part.set(at), wanted.set("")));
  wantsField.set(field ?? null);
  open(PREFERENCES);
  if (!field) wantsSearch.update((n) => n + 1);
}

/** Opens a file of an unknown kind as text. The message says when it is none. */
export function openAsText(path: string) {
  if (!openText(path)) return;
  asText.update((all) => [...all, path]);
  put(panes());
}

/** Says a pane is the one in use. */
export function use(pane: number) {
  if (pane !== focused() && panes()[pane]) put(panes(), pane);
}

/** Moves a tab, or a file that is not open yet, to a place in a pane. */
export function move(path: string, pane: number, at = Infinity) {
  const from = panes()[pane]?.tabs.indexOf(path) ?? -1;
  const place = from >= 0 && from < at ? at - 1 : at;
  const next = panes().map((p) => without(p, path));
  const tabs = [...next[pane].tabs];
  tabs.splice(Math.min(place, tabs.length), 0, path);
  next[pane] = { tabs, on: path };
  settle(next, pane);
}

/** Moves a tab to a pane of its own at this side. */
export function moveToSide(path: string, side: "left" | "right") {
  if (split()) return move(path, side === "left" ? 0 : 1);
  const rest = without(panes()[0], path);
  const own = { tabs: [path], on: path };
  put(side === "left" ? [own, rest] : [rest, own], side === "left" ? 0 : 1);
}
export const openToSide = (path: string) => (split() ? move(path, panes()[0].tabs.includes(path) ? 1 : 0) : moveToSide(path, "right"));

/** Shows the panes without one that lost its last tab. */
function settle(next: Pane[], front: number) {
  if (next.length < 2 || next.every((p) => p.tabs.length)) return put(next, front);
  const keep = next.filter((p) => p.tabs.length);
  put(keep.length ? keep : [{ tabs: [], on: null }], 0);
}

/** Splits the window, with the tab in front at the right, or puts both sides together again. */
export function toggleSplit() {
  const [a, b] = panes();
  if (b) return put([{ tabs: [...a.tabs, ...b.tabs], on: inFront() ?? a.on ?? b.on }], 0);
  if (a.on && a.tabs.length > 1) moveToSide(a.on, "right");
  else put([a, { tabs: [], on: null }], 1);
}

/** Closes a tab. It stays when its changes could not be saved. */
export function close(path: string): boolean {
  const pane = panes().findIndex((p) => p.tabs.includes(path));
  if (pane < 0) return true;
  if (path === PLAY) {
    endGame();
    settle(panes().map((p) => without(p, path)), focused());
    return true;
  }
  if (!(isDrawing(kindOf(path)) ? dropScene(path) : dropText(path))) {
    open(path);
    tell(`${nameOf(path)} is not saved yet. Choose which version to keep, then close it.`);
    return false;
  }
  closed.push({ path, pane, at: panes()[pane].tabs.indexOf(path) });
  canReopen.set(true);
  settle(panes().map((p) => without(p, path)), focused());
  return true;
}
export function closeOthers(path: string) {
  for (const t of panes().find((p) => p.tabs.includes(path))?.tabs ?? []) if (t !== path) close(t);
  open(path);
}
export function closeFront() {
  const path = inFront();
  if (path) close(path);
  else if (split()) toggleSplit();
}
export function reopen() {
  const last = closed.pop();
  canReopen.set(closed.length > 0);
  if (!last) return;
  if (!isThere(last.path)) return reopen();
  if (panes().some((p) => p.tabs.includes(last.path))) open(last.path);
  else move(last.path, Math.min(last.pane, panes().length - 1), last.at);
}
export function step(by: 1 | -1) {
  const p = panes()[focused()];
  if (p.on && p.tabs.length > 1) open(p.tabs[(p.tabs.indexOf(p.on) + by + p.tabs.length) % p.tabs.length]);
}

/** Opens the document a [[link]] names. */
export function followLink(name: string) {
  const want = name.toLowerCase().replace(/\.md$/, "");
  const found = project()?.files.find((f) => f.kind === "doc" && `/${f.path.toLowerCase().slice(0, -3)}`.endsWith(`/${want}`));
  if (found) open(found.path);
  else tell(`There is no document called "${name}" yet.`);
}

/** Plays the timeline of the scene or clip on the stage. */
export function togglePlay() {
  if (playing()) stop();
  else if (stageOn()) play();
}

// ---- the game ----

/** Saves everything, since the game reads the files. */
function savedToPlay(): boolean {
  stop();
  if (settled()) return true;
  tell(`${nameOf(unsaved()[0])} is not saved yet. Choose which version to keep, then play.`);
  return false;
}

/** Starts the game anew and brings its tab to the front. A new tab goes beside the scene when there are two sides. */
export function playGame() {
  const path = gameScene();
  if (!path || !savedToPlay()) return;
  startGame(path);
  const beside = panes().findIndex((p) => p.on === path);
  open(PLAY, split() && beside >= 0 ? 1 - beside : focused());
}
export function playAgain() {
  if (savedToPlay()) restartGame();
}
/** Play and Ctrl+Enter: starts the game or film from wherever one is, or ends it and goes back to the scene. */
export function toggleGame() {
  if (inFront() !== PLAY) return playGame();
  const from = game().scene;
  close(PLAY);
  if (kinds().has(from)) open(from);
}

/** Makes a document or a scene and opens it. True when it worked. */
export function add(kind: "doc" | "scene", name: string): boolean {
  const path = make(kind, name);
  if (path) open(path);
  return !!path;
}

// ---- the project ----

/** What window.yaml holds: the last project, where the window is, and the layout as it is now. */
type KeptWindow = { project: string; window: { mode: WindowMode; x: number; y: number; width: number; height: number }; layout: Omit<Layout, "name"> };
/** What is kept for each project. */
type KeptProject = { folder: string; sides: Pane[]; front: number; folders: Record<string, "open" | "closed">; loop: boolean; "export-to": string | null };
/** How projects were remembered before, in the app's own storage. */
type Old = { panes: Pane[]; focused: number; ratio: number; both?: boolean; share?: number; folders?: Record<string, boolean>; loop?: boolean; exportDir?: string | null };

/** Off while a project's tabs are being read back. */
let remembering = false;
/** What was kept for this start, and what changed since. */
let kept: Partial<KeptWindow> = (!isTest() && remembered<KeptWindow>("window")) || {};

const between = (n: unknown, least: number, most: number, usual: number) => (typeof n === "number" && n >= least && n <= most ? n : usual);
const tidy = (n: number) => Math.round(n * 100) / 100;
export const layoutNow = (): Omit<Layout, "name"> => ({
  panel: panelOn() ? panelSide() : "hidden", width: Math.round(panelWidth()), show: panelBoth() ? "both" : panelTab(), share: tidy(panelShare()), split: split() ? tidy(ratio()) : "none", footer: footerOn(),
});
/** Shows the panel and the footer like this. The sides are not touched. */
function arrange(l: Partial<Layout>) {
  batch(() => {
    panelOn.set(l.panel !== "hidden");
    if (l.panel === "left" || l.panel === "right") panelSide.set(l.panel);
    panelWidth.set(fitPanel(between(l.width, 0, Infinity, PANEL)));
    panelBoth.set(l.show === "both");
    if (l.show !== "both") panelTab.set(l.show === "properties" ? "properties" : "files");
    panelShare.set(between(l.share, 0.2, 0.8, 0.45));
    ratio.set(between(l.split, 0.2, 0.8, 0.5));
    footerOn.set(l.footer !== false);
  });
}

export function remember() {
  if (project() && !remembering) return;
  const p = project();
  kept = { ...kept, ...(p ? { project: p.root } : {}), layout: layoutNow() };
  keep("window", kept);
  if (!p) return;
  const closedOrOpen = Object.entries(folders()).map(([id, on]) => [id.replace(/\/$/, ""), on ? "open" : "closed"] as const);
  // A game does not come back by itself.
  const sides = panes().map((x) => without(x, PLAY));
  keep("project", { folder: p.root, sides, front: focused(), folders: Object.fromEntries(closedOrOpen), loop: looping(), "export-to": exportDir() } satisfies KeptProject);
}

/** Where the window was. A test's window stays as the test made it. */
export function startPlace(): WindowPlacement | null {
  const w = kept.window;
  if (isTest() || !w || ![w.x, w.y, w.width, w.height].every(Number.isFinite)) return null;
  return { mode: ["maximized", "fullScreen"].includes(w.mode) ? w.mode : "normal", bounds: { origin: { x: w.x, y: w.y }, size: { width: w.width, height: w.height } } };
}
/** The window was moved, or is larger or smaller. */
export function placed(at?: WindowPlacement) {
  if (!at || isTest()) return;
  const { origin, size } = at.bounds;
  kept = { ...kept, window: { mode: at.mode ?? "normal", x: Math.round(origin.x), y: Math.round(origin.y), width: Math.round(size.width), height: Math.round(size.height) } };
  keep("window", kept);
}

/** Takes something over from the app's own storage, where it was kept before, once. */
async function takeOver<T>(name: string, use: (was: string) => T): Promise<T | undefined> {
  const was = await Storage.getItem(name).catch(() => null);
  if (was === null) return undefined;
  const used = use(was);
  // Only what is written elsewhere may go here.
  if (keepNow()) void Storage.removeItem(name).catch(() => {});
  return used;
}

/** A side as it was, without files that are gone. */
function sideOf(x: Partial<Pane>): Pane {
  const tabs = (Array.isArray(x?.tabs) ? x.tabs : []).filter(isThere);
  return { tabs, on: x?.on && tabs.includes(x.on) ? x.on : (tabs[0] ?? null) };
}

/** Brings back what was kept for a project. False when there is nothing to bring back. */
function bringBack(s: Partial<KeptProject> | null): boolean {
  if (!s || !Array.isArray(s.sides) || !s.sides.length) return false;
  batch(() => {
    folders.set(Object.fromEntries(Object.entries(s.folders ?? {}).map(([id, how]) => [`${id}/`, how === "open"])));
    if (typeof s.loop === "boolean") looping.set(s.loop);
    exportDir.set(typeof s["export-to"] === "string" ? s["export-to"] : null);
  });
  settle(s.sides.slice(0, 2).map(sideOf), s.front === 1 ? 1 : 0);
  return true;
}

function fromOld(was: string): boolean {
  try {
    const s = JSON.parse(was) as Old;
    batch(() => {
      ratio.set(between(s.ratio, 0.2, 0.8, 0.5));
      panelBoth.set(!!s.both);
      panelShare.set(between(s.share, 0.2, 0.8, 0.45));
    });
    const how = Object.entries(s.folders ?? {}).map(([id, on]) => [id.replace(/\/$/, ""), on ? "open" : "closed"] as const);
    return bringBack({ sides: s.panes, front: s.focused, folders: Object.fromEntries(how), loop: s.loop, "export-to": s.exportDir });
  } catch {
    return false;
  }
}

export async function openProject(root: string, create = false) {
  remembering = false;
  const p = enter(root, create);
  if (!p) {
    remembering = !!project();
    return;
  }
  endGame();
  closed = [];
  batch(() => {
    canReopen.set(false);
    focused.set(0);
    panes.set([{ tabs: [], on: null }]);
    asText.set([]);
    folders.set({});
    looping.set(setting<boolean>("playback.loop"));
    captionsOn.set(setting<boolean>("playback.captions"));
    exportDir.set(null);
  });
  const was = remembered<KeptProject>("project");
  if (was) {
    remembering = true;
    if (bringBack(was)) return;
  } else {
    const old = await takeOver(`tabs:${p.root}`, (text) => {
      if (project()?.root !== p.root || remembering) return true;
      remembering = true;
      // Something may have been opened while waiting.
      if (panes().some((x) => x.tabs.length)) return (remember(), true);
      return fromOld(text);
    });
    if (old || project()?.root !== p.root || (remembering && old === undefined)) return;
    remembering = true;
    if (panes().some((x) => x.tabs.length)) return remember();
  }
  const first = p.files.find((f) => f.path === "docs/game-design.md") ?? p.files.find((f) => f.kind === "doc");
  const stage = p.files.find((f) => f.kind === "scene");
  const tabs = [first, stage].flatMap((f) => (f ? [f.path] : []));
  put([{ tabs, on: tabs[0] ?? null }], 0);
}

// ---- layouts ----

/** Shows a layout. No tab is closed. */
export function pickLayout(name: string) {
  const l = layouts().find((x) => x.name === name);
  if (l) showLayout(l);
}
export function showLayout(l: Omit<Layout, "name">) {
  focusMode.set(false);
  if ((l.split !== "none") !== split()) toggleSplit();
  const sides = ratio();
  arrange(l);
  // With one side there is nothing to divide, and the last share stays.
  if (l.split === "none") ratio.set(sides);
  remember();
}

/** Writes the layout as it is now under a name, into layouts.yaml. False when that did not go. */
export function saveLayout(name: string): boolean {
  // The name of a setting has its parts in quotes.
  const called = name.replace(/"/g, "").trim();
  if (!called) return (tell("Give it a name with letters or numbers."), false);
  return !!attempt(() => {
    for (const [name, value] of Object.entries(layoutNow())) setSetting(`${layoutPath(called)}.${name}`, value);
    return true;
  });
}

/** Saves everything. False when something could not be saved and would be lost; it is brought to the front. */
export function settled(): boolean {
  saveAll();
  const left = unsaved();
  if (!left.length) return true;
  open(left[0]);
  return false;
}

export async function pickProject(create: boolean) {
  if (!settled()) return tell("Something is not saved yet. Choose which version to keep first.");
  try {
    const path = await FileDialog.openFolder({ title: create ? "Choose a folder for the new project" : "Open a project folder" });
    if (path && settled()) await openProject(path, create);
  } catch (e) {
    tell(e instanceof Error ? e.message : String(e));
  }
}

/** Waits for the export to clean up, so no half file stays behind. */
function stopAndQuit() {
  cancelExport();
  const wait = setInterval(() => {
    if (job()?.busy) return;
    clearInterval(wait);
    quit();
  }, 100);
}

export function quit() {
  if (job()?.busy) {
    Application.cancelQuitRequest();
    return message.set({ text: "An export is still running.", label: "Stop it and quit", run: () => (message.set(null), stopAndQuit()) });
  }
  if (settled()) return Application.quit();
  Application.cancelQuitRequest();
  message.set({ text: `${nameOf(unsaved()[0])} is not saved yet. Choose which version to keep, then quit.`, label: "Quit without saving", run: () => Application.quit() });
}

/** Closes the tab of a file that is not there any more, whatever was typed in it. */
export function closeGone(path: string): boolean {
  if (!isGone(path)) return false;
  dropText(path, true);
  settle(panes().map((p) => without(p, path)), focused());
  return true;
}

/** The tabs whose file was missing the last time we looked. */
let missing = new Set<string>();
/** The message about a mistake in your own settings, while it stands. */
let told: { words: string; shown: object } | null = null;
/** Follows the settings files, and says what is wrong in them, one after the other. */
export function lookAtOwn() {
  lookAtSettings();
  if (told && message() !== told.shown) told = null;
  if (told && !mistakes().some((m) => wordsOf(m) === told!.words)) message.set((told = null));
  if (message()) return;
  const m = nextMistake();
  if (!m) return;
  const shown = { text: wordsOf(m), label: "Open", run: () => (message.set(null), openMistake(m)) };
  message.set(shown);
  told = { words: wordsOf(m), shown };
}

function look() {
  lookAtOwn();
  if (!project()) return lookAtTexts();
  if (lookOutside()) return;
  // The count is in the footer, which focus mode hides.
  if (!focusMode() && footerOn()) lookForProblems();
  const gone = panes().flatMap((p) => p.tabs).filter((t) => isFile(t) && !kinds().has(t) && isGone(t));
  // Some programs replace a file by removing it first, so look twice.
  for (const path of gone.filter((t) => missing.has(t) && !isUnsaved(t))) {
    if (!(isDrawing(kindOf(path)) ? dropScene(path) : dropText(path, true))) continue;
    settle(panes().map((p) => without(p, path)), focused());
    tell(`${nameOf(path)} was removed from the project.`);
  }
  missing = new Set(gone);
}

export async function start() {
  if (isTest()) {
    // Which folder this start has is only known now.
    const state = useState(await Storage.getItem("state").catch(() => null));
    await Storage.setItem("state", state).catch(() => {});
    kept = remembered<KeptWindow>("window") ?? {};
  }
  if (kept.layout) arrange(kept.layout);
  setInterval(look, 1000);
  const given = startupProject();
  const last = given ?? kept.project ?? (await takeOver("project", (path) => (keep("window", (kept = { ...kept, project: path })), path)));
  if (!last) return;
  await openProject(last);
  // A project that has moved is no reason to greet people with an error.
  if (!given && !project()) message.set(null);
}

/** The row chosen in the tree: the file in front, until the arrow keys move on. */
export const chosen = linkedSignal<string | null>(() => inFront());
