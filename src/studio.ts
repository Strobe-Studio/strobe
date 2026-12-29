// The engine's side of the window: scenes, sound and the text of open files. The scenes themselves
// live in Rust (strobe-core). Which tabs are open is in tabs.ts.
import { batch, effect, type Signal, signal } from "nsh";
import { Studio } from "strobe-native";
import { readSettings, setting } from "./settings";

/** What a tab shows. "play" is the running game, "preferences" the settings and "notes" the list of notes, which are no files. */
export type Kind = "doc" | "scene" | "clip" | "text" | "code" | "table" | "map" | "tiles" | "image" | "sound" | "music" | "font" | "video" | "model" | "other" | "play" | "preferences" | "notes";
/** Whether a file is a drawing with a stage and a timeline: a scene or a clip. The engine holds both the same way. */
export const isDrawing = (kind?: Kind) => kind === "scene" || kind === "clip";
/** How the files of scenes and clips end. Nothing else in the window knows. */
export const DRAWING = /\.(scene|clip)\.(yaml|json)$/i;
/** Whether a path is that of a scene or a clip, by its ending. */
export function drawingOf(path: string) {
  return (path.match(DRAWING)?.[1].toLowerCase() as "scene" | "clip" | undefined) ?? null;
}
export type FileEntry = { path: string; kind: Kind };
export type Project = { root: string; name: string; files: FileEntry[] };
export type Ease = "linear" | "in" | "out" | "smooth";
export type Tool = "select" | "rect" | "ellipse" | "line" | "pencil";
export type Key = { at: number; tween: Ease | null; empty: boolean };
export type Layer = { id: string; name: string; hidden: boolean; locked: boolean; keys: Key[] };
export type Style = { fill: string | null; stroke: string | null; width: number; opacity: number };
export type SceneState = {
  path: string; name: string; frame: number; length: number; fps: number; background: string;
  captions: { at: number; text: string }[]; tool: Tool; layer: string; layers: Layer[]; onKey: boolean; canTween: boolean; tween: Ease | null;
  selected: number; shape: { x: number; y: number; w: number; h: number; rot: number } | null; style: Style;
  canUndo: boolean; canRedo: boolean; dirty: boolean; conflict: boolean; dragging: boolean; error: string | null;
};

export const project = signal<Project | null>(null);
/** The engine's current scene: the one on the stage. */
export const scene = signal<SceneState | null>(null);
/** The scene that was on the stage last, also when its tab is closed or a clip is there now. */
export const lastScene = signal<string | null>(null);
/** Goes up with every change, so the stage draws again. */
export const revision = signal(0);
export const playing = signal(false);
export const playFrame = signal(1);
/** Whether playing starts over at the end. */
export const looping = signal(true);
/** Whether the scene's captions are shown. */
export const captionsOn = signal(true);
// The stage takes the color around it from the engine, and has to draw again for it.
effect(() => {
  setting("stage.around");
  setTimeout(() => revision.update((r) => r + 1));
});
/** What to tell the user, with something they can do about it. leave is what they can do in the place of Dismiss. */
export const message = signal<{ text: string; label?: string; run?: () => void; leave?: { label: string; run: () => void } } | null>(null);
/** The scenes that have changes no file has yet. */
export const unsavedScenes = signal<Record<string, true>>({});

const saveAfter = () => setting<number>("saving.after") * 1000;
let sceneTimer: ReturnType<typeof setTimeout> | undefined;

const words = (e: unknown) => (e instanceof Error ? e.message : String(e));
export const tell = (text: string) => message.set({ text });
/** Runs f, and shows what went wrong instead of failing. */
export function attempt<T>(f: () => T): T | undefined {
  try {
    return f();
  } catch (e) {
    tell(words(e));
    return undefined;
  }
}

// ---- scenes ----

/** The scenes the engine holds. */
const held = new Set<string>();

function show(json: string) {
  const s = JSON.parse(json) as SceneState;
  const before = scene();
  // Layers and captions are left out when they have not changed.
  s.layers ??= before?.path === s.path ? before.layers : [];
  s.captions ??= before?.path === s.path ? before.captions : [];
  batch(() => {
    scene.set(s);
    revision.update((r) => r + 1);
    if (s.error) tell(s.error);
    else if (message() && !message()!.run) message.set(null);
    if (!!unsavedScenes()[s.path] !== s.dirty) {
      const { [s.path]: _, ...rest } = unsavedScenes();
      unsavedScenes.set(s.dirty ? { ...rest, [s.path]: true } : rest);
      if (!s.dirty) {
        checkSoon();
        // Those on frames may have moved with them.
        lookAtNotes();
      }
    }
  });
  clearTimeout(sceneTimer);
  if (s.dirty && !s.conflict) sceneTimer = setTimeout(saveScene, saveAfter());
}

/** Runs one editing command. They are listed in crates/strobe-core/src/editor.rs. */
export function run(command: { do: string; [key: string]: unknown }) {
  if (!scene()) return;
  if (playing() && command.do !== "save") stop();
  attempt(() => show(Studio.run(JSON.stringify(command))));
}

export function saveScene() {
  const s = scene();
  if (!s?.dirty || s.conflict || folderGone) return;
  // In the middle of a drag, wait for it to end.
  if (s.dragging) sceneTimer = setTimeout(saveScene, saveAfter());
  else attempt(() => show(Studio.run('{"do":"save"}')));
}

/** What is selected on the stage, with the names that people gave. */
export const selection = () => (scene() ? (JSON.parse(Studio.selection()) as { id: string; name: string | null }[]) : []);
/** Starts the person's own agent in their own terminal. */
export const openTerminal = () => Studio.openAgent();

/** Puts a scene on the stage. The one before it is saved and stays open in the engine. */
export function useScene(path: string): boolean {
  if (scene()?.path === path) return true;
  stop();
  saveScene();
  return !!attempt(() => {
    show(Studio.openScene(path));
    held.add(path);
    if (drawingOf(path) !== "clip") lastScene.set(path);
    // Someone may have changed the file while another scene was on the stage.
    const changed = Studio.refresh();
    if (changed) show(changed);
    return true;
  });
}

/** Lets go of a scene. False when it has changes that could not be saved. */
export function dropScene(path: string): boolean {
  if (!held.has(path)) return true;
  if (scene()?.path === path) {
    stop();
    saveScene();
  }
  if (unsavedScenes()[path] || !attempt(() => (Studio.closeScene(path), true))) return false;
  held.delete(path);
  if (scene()?.path === path) {
    clearTimeout(sceneTimer);
    scene.set(null);
  }
  return true;
}

// ---- playing ----

export function stop() {
  if (!playing()) return;
  Studio.silence();
  const at = playFrame();
  playing.set(false);
  attempt(() => show(Studio.run(JSON.stringify({ do: "set_frame", frame: at }))));
}

export function play() {
  const s = scene();
  if (!s || s.dragging) return;
  // From the end there is nothing left to play.
  if (!looping() && s.frame >= s.length) attempt(() => show(Studio.run('{"do":"set_frame","frame":1}')));
  const from = scene()!.frame;
  playFrame.set(from);
  rounds = 0;
  // First, because opening the speakers takes a moment.
  startSound(from);
  playing.set(true);
}

function startSound(frame: number) {
  attempt(() => Studio.sound(frame));
}

/** How often the scene has started over since Play. */
let rounds = 0;
/** The stage shows this frame while it plays. */
export function shown(frame: number, round: number) {
  if (!playing()) return;
  // Round again from the start: so does the sound.
  if (round > rounds) startSound(1);
  rounds = round;
  playFrame.set(frame);
}
/** The scene played once and is at its end. */
export function ended(frame: number) {
  if (!playing()) return;
  playFrame.set(frame);
  stop();
}

// ---- text files ----

/** An open text file. Each has its own text, stamp and state, whichever tab is in front. */
export type OpenText = {
  path: string;
  /** What is in the editor now. */
  text: Signal<string>;
  /** What the editor was last given from outside. */
  given: Signal<string>;
  /** Goes up when the editor has to start over. */
  round: Signal<number>;
  saved: Signal<boolean>;
  conflict: Signal<boolean>;
  stamp: string;
  onDisk: string;
  timer?: ReturnType<typeof setTimeout>;
  /** Takes in what is typed beside the text, in a cell of a table, before everything is saved. */
  settle?: () => void;
};
const texts = new Map<string, OpenText>();
export const textOf = (path: string) => texts.get(path);

function readText(path: string) {
  const { text, stamp } = JSON.parse(Studio.read(path)) as { text: string; stamp: string };
  // The editor writes line ends as a single character.
  return { text: text.replace(/\r\n/g, "\n"), stamp };
}

/** Reads a text file unless it is open already. False when it cannot be read. */
export function openText(path: string): boolean {
  if (texts.has(path)) return true;
  return !!attempt(() => {
    const { text, stamp } = readText(path);
    texts.set(path, { path, text: signal(text), given: signal(text), round: signal(0), saved: signal(true), conflict: signal(false), stamp, onDisk: text });
    return true;
  });
}

/** Takes the file's text, over whatever is in the editor. */
export function reloadText(t: OpenText) {
  attempt(() => {
    const { text, stamp } = readText(t.path);
    clearTimeout(t.timer);
    t.stamp = stamp;
    t.onDisk = text;
    batch(() => {
      // The editor was given this very text before, and would not notice it a second time.
      if (t.given() === text && t.text() !== text) t.round.update((n) => n + 1);
      t.text.set(text);
      t.given.set(text);
      t.saved.set(true);
      t.conflict.set(false);
    });
  });
}

export function typed(t: OpenText, text: string) {
  if (text === t.text()) return;
  batch(() => {
    t.text.set(text);
    t.saved.set(text === t.onDisk);
  });
  clearTimeout(t.timer);
  t.timer = setTimeout(() => saveText(t), saveAfter());
}

export function saveText(t: OpenText, over = false) {
  clearTimeout(t.timer);
  if (folderGone || (!over && (t.saved() || t.conflict()))) return;
  const text = t.text();
  try {
    t.stamp = Studio.write(t.path, text, over ? null : t.stamp);
    t.onDisk = text;
    checkSoon();
    batch(() => {
      t.saved.set(true);
      t.conflict.set(false);
    });
  } catch (e) {
    if (words(e).includes("changed-on-disk")) t.conflict.set(true);
    else tell(words(e));
  }
}

/** Closes a text file. False when it has changes that could not be saved. */
export function dropText(path: string, sure = false): boolean {
  const t = texts.get(path);
  if (!t) return true;
  if (!sure) (t.settle?.(), saveText(t));
  if (!sure && !t.saved()) return false;
  clearTimeout(t.timer);
  texts.delete(path);
  return true;
}

export function saveAll() {
  for (const t of texts.values()) (t.settle?.(), saveText(t));
  saveScene();
}

/** The files that still have changes no file has. */
export const unsaved = () => [...[...texts.values()].filter((t) => !t.saved()).map((t) => t.path), ...Object.keys(unsavedScenes())];

// ---- the project ----

/** Opens a folder as the project, or starts one in it. Everything open before is let go. */
export function enter(root: string, create: boolean): Project | undefined {
  return attempt(() => {
    const { news, ...p } = JSON.parse(create ? Studio.create(root) : Studio.open(root)) as Project & { news: string | null };
    readSettings();
    clearTimeout(sceneTimer);
    for (const t of texts.values()) clearTimeout(t.timer);
    texts.clear();
    held.clear();
    Studio.silence();
    batch(() => {
      playing.set(false);
      scene.set(null);
      lastScene.set(null);
      unsavedScenes.set({});
      message.set(news ? { text: news } : null);
      problems.set([]);
      project.set(p);
    });
    sizes.clear();
    folderGone = false;
    left = "";
    asked = null;
    checked = 0;
    checkSoon();
    notes.set([]);
    lookAtNotes(true);
    return p;
  });
}

export function refreshFiles() {
  attempt(() => {
    const next = JSON.parse(Studio.files()) as Project;
    if (JSON.stringify(next) !== JSON.stringify(project())) {
      project.set(next);
      checkSoon();
    }
  });
}

/** Makes a document or a scene, and answers with its path. */
export function make(kind: "doc" | "scene", name: string): string | undefined {
  const path = attempt(() => (kind === "doc" ? Studio.addDoc(name) : Studio.addScene(name)));
  if (path) refreshFiles();
  return path;
}

/** How wide and high a scene is. */
const sizes = new Map<string, [number, number]>();
export function sizeOf(path: string): [number, number] {
  if (!sizes.has(path)) {
    const size = attempt(() => JSON.parse(Studio.sceneSize(path)) as [number, number]);
    if (!size) return [1280, 720];
    sizes.set(path, size);
  }
  return sizes.get(path)!;
}

/** Something that is wrong in the project. */
export type Problem = { path: string; line: number | null; says: string };
export const problems = signal<Problem[]>([]);
const CHECK_EVERY = 4000;
/** Something was saved since the last check. */
let stale = false;
let checked = 0;
export const checkSoon = () => void (stale = true);
/** Called every second while the count can be seen. The engine looks beside us; asking is what starts it. */
export function lookForProblems() {
  if (!stale || !project() || Date.now() - checked < CHECK_EVERY) return;
  const answer = attempt(() => JSON.parse(Studio.check()) as { busy: boolean; findings: Problem[] | null });
  if (answer?.findings) problems.set(answer.findings);
  if (answer?.busy) return;
  stale = false;
  checked = Date.now();
}

// ---- exporting ----

export type Job = { busy: boolean; done: number; total: number; out: string | null; error: string | null };
/** The export under way, or the last one until it is put away. */
export const job = signal<Job | null>(null);
let watch: ReturnType<typeof setInterval> | undefined;
/** Starts an export. False when it could not start. */
export function startExport(what: { path: string; out: string; from: number; to: number; width: number }): boolean {
  saveScene();
  return !!attempt(() => {
    Studio.exportStart(JSON.stringify(what));
    const look = () => {
      const now = JSON.parse(Studio.exportState()) as Job;
      if (!now.busy) clearInterval(watch);
      // After a cancel there is no file and nothing went wrong.
      job.set(now.busy ? { ...now, out: what.out } : now.out || now.error ? now : null);
    };
    clearInterval(watch);
    watch = setInterval(() => attempt(look), 250);
    look();
    return true;
  });
}
/** Asks the export to stop. It is gone when what it had made is removed. */
export const cancelExport = () => void attempt(() => Studio.exportCancel());

/** Where a file is on this computer, and its size. */
export const infoOf = (path: string) => attempt(() => JSON.parse(Studio.info(path)) as { full: string; bytes: number });
/** Whether a scene has nothing in it to see or run. */
export const isBlank = (path: string) => { try { return Studio.sceneBlank(path); } catch { return false; } };
/** The cells of a CSV's text. Row 0 has the names of the columns. */
export const cellsOf = (text: string) => JSON.parse(Studio.table(text)) as string[][];
export const startupProject = () => Studio.startup();
/** What was kept for this start, about the window or the open project. */
export function remembered<T>(what: "window" | "project") {
  const kept = Studio.remembered(what);
  return kept ? (JSON.parse(kept) as Partial<T> | null) : null;
}
export const keep = (what: "window" | "project", value: object) => Studio.remember(what, JSON.stringify(value));
/** Writes at once what is kept. False when that did not go. */
export const keepNow = () => Studio.rememberNow();
/** Each start of a test has a state folder of its own, unless it goes on where another stopped. */
export const isTest = () => Studio.testing();
export function useState(name: string | null) {
  const state = Studio.useState(name);
  // The settings of a test lie in there too.
  readSettings();
  return state;
}
export const isGone = (path: string) => attempt(() => Studio.stamp(path)) === "";

// ---- the notes ----

/** What a note is about: words, frames, an area, a shot, some cells, or null for the whole file. */
export type NoteOn = { text?: string; line?: number; frame?: number; to?: number; layer?: string; area?: number[]; shot?: string; cells?: number[] };
export type Note = { id: string; path: string; on: NoteOn | null; state: "open" | "answered" | "done"; says: { who: string; at: string; text: string }[]; /** In words. */ place: string; gone: boolean };
export const notes = signal<Note[]>([]);
/** Takes the notes that somebody wrote or changed. */
export function lookAtNotes(again = false) {
  const news = attempt(() => Studio.notesNew(again));
  if (!news) return;
  notes.set((JSON.parse(news) as { notes: Note[] }).notes);
  // One that cannot be read is a problem.
  checkSoon();
}
type Spot = { line: number; column: number };
/** Where the words of a file's notes are in this text, by the notes' ids. Null: they are gone. */
export const findNotes = (path: string, text: string) => JSON.parse(Studio.noteFind(path, text)) as Record<string, { from: Spot; to: Spot } | null>;
const changing = (act: () => unknown) => !!attempt(() => (act(), lookAtNotes(), true));
export const addNote = (path: string, on: NoteOn | { doc: string; from: Spot; to: Spot } | null, text: string) => changing(() => Studio.noteAdd(path, JSON.stringify(on), text));
/** Says more, which opens it again. */
export const sayNote = (id: string, text: string) => changing(() => Studio.noteSay(id, text));
export const doneNote = (id: string) => changing(() => Studio.noteDone(id));
/** Where the scene is on a stage of this size: its place and how large it is there. */
export const stageFit = (width: number, height: number) => JSON.parse(Studio.stageFit(width, height) ?? "null") as [number, number, number] | null;

// ---- the history ----

/** The project's folder is not there. Nothing is saved then, or it would come back with one file in it. */
let folderGone = false;
/** What the person wants to leave as it is. */
let left = "";
/** The question whether to put files back, while it stands. */
let asked: { about: string; shown: object } | null = null;

/** Keeps the versions before, and asks when many files are gone. True while everything has to stay as it is. */
function lookAtHistory(): boolean {
  const now = JSON.parse(Studio.historyLook()) as { folder: number | null; gone: { step: string; count: number } | null; error: string | null } | null;
  const was = folderGone;
  folderGone = now?.folder != null;
  // What was typed meanwhile can be saved now.
  if (was && !folderGone) saveAll();
  if (now?.error) tell(now.error);
  const count = now?.folder ?? now?.gone?.count;
  const about = count == null ? "" : `${now!.gone?.step ?? "folder"} ${count}`;
  if (!about || about === left) {
    if (asked && message() === asked.shown) message.set(null);
    asked = null;
    if (!about) left = "";
    return folderGone;
  }
  if (asked?.about !== about || message() !== asked.shown) {
    const step = folderGone ? null : now!.gone!.step;
    const leave = { label: "Leave it", run: () => ((left = about), message.set(null)) };
    // Without a history there is nothing to put back.
    const shown = count ? { text: `${count} ${count === 1 ? "file" : "files"} of this project are gone.`.replace("1 file of this project are", "1 file of this project is"), label: "Put them back", run: () => void putBack(step, about), leave } : { text: "The folder of this project is gone.", leave };
    message.set(shown);
    asked = { about, shown };
  }
  return true;
}

async function putBack(step: string | null, about: string) {
  // Not asked again while it works.
  left = about;
  message.set(null);
  try {
    const missing = JSON.parse(await Studio.putBack(step)) as string[];
    left = "";
    lookOutside();
    if (missing.length) tell(`${missing.join(", ")} could not be put back: it is larger than 50 MB, so it was not kept.`);
  } catch (e) {
    tell(words(e));
  }
}

/** Shows what others (often agents) changed in the open files. True while files are gone and nothing may move. */
export function lookOutside(): boolean {
  if (!project()) return false;
  if (lookAtHistory()) return true;
  refreshFiles();
  if (!playing()) {
    const changed = attempt(() => Studio.refresh());
    if (changed) show(changed);
  }
  lookAtTexts();
  lookAtNotes();
  return false;
}
/** The open texts, among them your own settings files, which need no project. */
export function lookAtTexts() {
  for (const t of texts.values()) {
    if (t.conflict()) continue;
    const now = attempt(() => Studio.stamp(t.path));
    if (!now || now === t.stamp) continue;
    if (t.saved()) reloadText(t);
    else t.conflict.set(true);
  }
}
