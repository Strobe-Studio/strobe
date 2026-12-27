// The tabs: what is open, where, and what is in front. Remembered for each project.
import { batch, computed, effect, linkedSignal, signal, Storage } from "nsh";
import { Application, FileDialog } from "nsh/desktop";
import { endGame, game, inView, restartGame, startGame } from "./game";
import {
  cancelExport, dropScene, dropText, enter, isDrawing, isGone, job, type Kind, lastScene, looping, lookForProblems, lookOutside, make, message, openText, play, playing, project, saveAll, scene, startupProject, stop, tell, unsaved, unsavedScenes, textOf, useScene,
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
/** What the right panel shows, or both at once, and then how much of its height Files has. */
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
export const naming = signal<"doc" | "scene" | null>(null);

/** The tab of the running game. No file has such a path. */
export const PLAY = "//Play";
export const isFile = (path: string) => path !== PLAY;

const kinds = computed(() => new Map(project()?.files.map((f) => [f.path, f.kind])));
/** Files of an unknown kind that turned out to be text. */
const asText = signal<string[]>([]);
export const kindOf = (path: string): Kind => (path === PLAY ? "play" : null) ?? (asText().includes(path) ? "text" : null) ?? kinds().get(path) ?? (path.endsWith(".scene.json") ? "scene" : path.endsWith(".clip.json") ? "clip" : path.endsWith(".md") ? "doc" : "other");
export const isText = (path: string) => ["doc", "text", "code", "table"].includes(kindOf(path));
/** A file's name as it is shown: with its extension, except for scenes and clips. */
export const nameOf = (path: string) => path.split("/").pop()!.replace(/\.(scene|clip)\.json$/, "");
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
/** Opens a file with the cursor at a place. Lines and columns count from 1, and line 0 is only the file. */
export function openAt(path: string, line: number, column = 1) {
  open(path);
  // The Markdown page has no lines.
  if (line && isText(path) && kindOf(path) !== "doc") goal.set({ path, line, column });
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
  if (!kinds().has(last.path)) return reopen();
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

export function togglePlay() {
  if (playing()) return stop();
  const path = playable();
  if (!path) return;
  if (!stageOn()) open(path);
  if (stageOn()) play();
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
/** Ctrl+Enter: plays the game, or ends it and goes back to the scene. */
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

type Saved = { panes: Pane[]; focused: number; ratio: number; both?: boolean; share?: number; folders?: Record<string, boolean>; loop?: boolean; exportDir?: string | null };
/** Off while a project's tabs are being read back. */
let remembering = false;
export function remember() {
  const p = project();
  if (!p || !remembering) return;
  void Storage.setItem(`tabs:${p.root}`, JSON.stringify({
    // A game does not come back by itself.
    panes: panes().map((p) => without(p, PLAY)), focused: focused(), ratio: ratio(), both: panelBoth(), share: panelShare(), folders: folders(), loop: looping(), exportDir: exportDir(),
  } satisfies Saved)).catch(() => {});
}

async function openProject(root: string, create = false) {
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
    panelTab.set("files");
    panelBoth.set(false);
    folders.set({});
    looping.set(true);
    exportDir.set(null);
  });
  void Storage.setItem("project", p.root).catch(() => {});
  const was = await Storage.getItem(`tabs:${p.root}`).catch(() => null);
  if (project()?.root !== p.root || remembering) return;
  remembering = true;
  // Something was opened while waiting.
  if (panes().some((x) => x.tabs.length)) return remember();
  try {
    const s = JSON.parse(was ?? "") as Saved;
    const back = s.panes.map((x) => {
      const tabs = x.tabs.filter((t) => kinds().has(t));
      return { tabs, on: x.on && tabs.includes(x.on) ? x.on : (tabs[0] ?? null) };
    });
    if (back.length) {
      batch(() => {
        ratio.set(s.ratio || 0.5);
        panelBoth.set(!!s.both);
        panelShare.set(s.share || 0.45);
        folders.set(s.folders ?? {});
        looping.set(s.loop ?? true);
        exportDir.set(s.exportDir ?? null);
      });
      return settle(back, s.focused);
    }
  } catch {
    // Nothing remembered: this project is new here.
  }
  const first = p.files.find((f) => f.path === "docs/game-design.md") ?? p.files.find((f) => f.kind === "doc");
  const stage = p.files.find((f) => f.kind === "scene");
  const tabs = [first, stage].flatMap((f) => (f ? [f.path] : []));
  put([{ tabs, on: tabs[0] ?? null }], 0);
}

/** Saves everything. False when something could not be saved and would be lost; it is brought to the front. */
function settled(): boolean {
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
function look() {
  lookOutside();
  // The count is in the footer, which focus mode hides.
  if (!focusMode()) lookForProblems();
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
  setInterval(look, 1000);
  const given = startupProject();
  const last = given ?? (await Storage.getItem("project").catch(() => null));
  if (!last) return;
  await openProject(last);
  // A project that has moved is no reason to greet people with an error.
  if (!given && !project()) message.set(null);
}

/** The row chosen in the tree: the file in front, until the arrow keys move on. */
export const chosen = linkedSignal<string | null>(() => inFront());
