// What is open and what can be done with it. The scene itself lives in Rust (strobe-core).
import { batch, signal, Storage } from "nsh";
import { FileDialog } from "nsh/desktop";
import { Studio } from "strobe-native";

export type FileEntry = { path: string; kind: "doc" | "scene" | "text" };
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
export const scene = signal<SceneState | null>(null);
/** Goes up with every change, so the stage draws again. */
export const revision = signal(0);
export const playing = signal(false);
export const playFrame = signal(1);
/** Whether the scene's captions are shown. */
export const captionsOn = signal(true);
export const message = signal<string | null>(null);
/** The open document. It is replaced as a whole when another one opens; typing changes docText only. */
export const doc = signal<{ path: string; text: string; formatted: boolean } | null>(null);
export const docText = signal("");
export const docConflict = signal(false);
export const docSaved = signal(true);

let docStamp = "";
let docOnDisk = "";
let sceneTimer: ReturnType<typeof setTimeout> | undefined;
let docTimer: ReturnType<typeof setTimeout> | undefined;
const SAVE_AFTER = 800;

const words = (e: unknown) => (e instanceof Error ? e.message : String(e));
/** Runs f, and shows what went wrong instead of failing. */
function attempt<T>(f: () => T): T | undefined {
  try {
    return f();
  } catch (e) {
    message.set(words(e));
    return undefined;
  }
}

// ---- the scene ----

function show(json: string) {
  const s = JSON.parse(json) as SceneState;
  // Layers and captions are left out when they have not changed.
  s.layers ??= scene()?.layers ?? [];
  s.captions ??= scene()?.captions ?? [];
  batch(() => {
    scene.set(s);
    revision.update((r) => r + 1);
    message.set(s.error);
  });
  clearTimeout(sceneTimer);
  if (s.dirty && !s.conflict) sceneTimer = setTimeout(saveScene, SAVE_AFTER);
}

/** Runs one editing command. They are listed in crates/strobe-core/src/editor.rs. */
export function run(command: { do: string; [key: string]: unknown }) {
  if (!scene()) return;
  if (playing() && command.do !== "save") stop();
  attempt(() => show(Studio.run(JSON.stringify(command))));
}

export function saveScene() {
  const s = scene();
  if (!s?.dirty || s.conflict) return;
  // In the middle of a drag, wait for it to end.
  if (s.dragging) sceneTimer = setTimeout(saveScene, SAVE_AFTER);
  else attempt(() => show(Studio.run('{"do":"save"}')));
}

function stop() {
  Studio.silence();
  const at = playFrame();
  playing.set(false);
  attempt(() => show(Studio.run(JSON.stringify({ do: "set_frame", frame: at }))));
}

export function togglePlay() {
  const s = scene();
  if (!s) return;
  if (playing()) return stop();
  if (s.dragging) return;
  playFrame.set(s.frame);
  // First, because opening the speakers takes a moment.
  startSound(s.frame);
  playing.set(true);
}

function startSound(frame: number) {
  attempt(() => Studio.sound(frame));
}

/** The stage shows this frame while it plays. */
export function shown(frame: number) {
  if (!playing()) return;
  // Round again from the start: so does the sound.
  if (frame < playFrame()) startSound(frame);
  playFrame.set(frame);
}

export function openScene(path: string) {
  saveAll();
  if (scene()?.dirty) return;
  playing.set(false);
  Studio.silence();
  attempt(() => show(Studio.openScene(path)));
}

// ---- documents ----

export function openDoc(path: string, formatted = true) {
  saveDoc();
  if (!docSaved()) return;
  attempt(() => {
    const { text, stamp } = JSON.parse(Studio.read(path)) as { text: string; stamp: string };
    // The editor writes line ends as a single character.
    const clean = text.replace(/\r\n/g, "\n");
    docStamp = stamp;
    docOnDisk = clean;
    batch(() => {
      docText.set(clean);
      docSaved.set(true);
      docConflict.set(false);
      doc.set({ path, text: clean, formatted: formatted && path.endsWith(".md") });
    });
  });
}

export function setFormatted(formatted: boolean) {
  const d = doc();
  if (d) doc.set({ ...d, text: docText(), formatted });
}

export function typed(text: string) {
  batch(() => {
    docText.set(text);
    docSaved.set(text === docOnDisk);
  });
  clearTimeout(docTimer);
  docTimer = setTimeout(saveDoc, SAVE_AFTER);
}

export function saveDoc(over = false) {
  const d = doc();
  clearTimeout(docTimer);
  if (!d || (docSaved() && !over) || (docConflict() && !over)) return;
  const text = docText();
  try {
    docStamp = Studio.write(d.path, text, over ? null : docStamp);
    docOnDisk = text;
    batch(() => {
      docSaved.set(true);
      docConflict.set(false);
    });
  } catch (e) {
    if (words(e).includes("changed-on-disk")) docConflict.set(true);
    else message.set(words(e));
  }
}

export function reloadDoc() {
  const d = doc();
  if (!d) return;
  batch(() => {
    docSaved.set(true);
    docConflict.set(false);
  });
  openDoc(d.path, d.formatted);
}

export function closeDoc() {
  saveDoc();
  if (docSaved()) doc.set(null);
}

/** Opens the document a [[link]] names. */
export function followLink(name: string) {
  const want = name.toLowerCase().replace(/\.md$/, "");
  const found = project()?.files.find((f) => f.kind === "doc" && (f.path.toLowerCase().slice(0, -3) === want || f.path.toLowerCase().slice(0, -3).endsWith("/" + want)));
  if (found) openDoc(found.path);
  else message.set(`There is no document called "${name}" yet.`);
}

// ---- the project ----

function enter(json: string) {
  const p = JSON.parse(json) as Project;
  batch(() => {
    project.set(p);
    scene.set(null);
    doc.set(null);
    docSaved.set(true);
    docConflict.set(false);
    playing.set(false);
    Studio.silence();
    message.set(null);
  });
  void Storage.setItem("project", p.root).catch(() => {});
  const first = p.files.find((f) => f.path === "docs/game-design.md") ?? p.files.find((f) => f.kind === "doc");
  const start = p.files.find((f) => f.kind === "scene");
  if (first) openDoc(first.path);
  if (start) openScene(start.path);
}

export function saveAll() {
  saveDoc();
  saveScene();
}

/** False when something could not be saved and would be lost. */
function settled() {
  saveAll();
  if (docSaved() && !scene()?.dirty) return true;
  message.set("Something is not saved yet. Choose which version to keep first.");
  return false;
}

export function openProject(path: string) {
  if (settled()) attempt(() => enter(Studio.open(path)));
}

export async function pickProject(create: boolean) {
  if (!settled()) return;
  try {
    const path = await FileDialog.openFolder({ title: create ? "Choose a folder for the new project" : "Open a project folder" });
    if (path) attempt(() => enter(create ? Studio.create(path) : Studio.open(path)));
  } catch (e) {
    message.set(words(e));
  }
}

export function refreshFiles() {
  attempt(() => {
    const next = JSON.parse(Studio.files()) as Project;
    if (JSON.stringify(next) !== JSON.stringify(project())) project.set(next);
  });
}

/** Makes a document or a scene and opens it. True when it worked. */
export function add(kind: "doc" | "scene", name: string): boolean {
  const path = attempt(() => (kind === "doc" ? Studio.addDoc(name) : Studio.addScene(name)));
  if (!path) return false;
  refreshFiles();
  if (kind === "doc") openDoc(path, false);
  else openScene(path);
  return true;
}

/** Shows what others (often agents) changed in the open files. */
function look() {
  if (!project()) return;
  refreshFiles();
  if (!playing()) {
    const changed = attempt(() => Studio.refresh());
    if (changed) show(changed);
  }
  const d = doc();
  if (!d || docConflict()) return;
  const now = attempt(() => Studio.stamp(d.path));
  if (!now || now === docStamp) return;
  if (docSaved()) openDoc(d.path, d.formatted);
  else docConflict.set(true);
}

export async function start() {
  setInterval(look, 1000);
  const given = Studio.startup();
  const last = given ?? (await Storage.getItem("project").catch(() => null));
  if (!last) return;
  openProject(last);
  // A project that has moved is no reason to greet people with an error.
  if (!given && !project()) message.set(null);
}
