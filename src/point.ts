// What the person means: which thing is in front and selected, in one line that any agent understands. The person copies it
// with Copy for AI, and an agent gets the same words from strobe window. And the way to the person's own agent.
import { Clipboard, computed, effect, signal } from "nsh";
import { game } from "./game";
import { list, setting } from "./settings";
import { attempt, isDrawing, openTerminal, playFrame, playing, project, scene, selection, tell, textOf } from "./studio";
import { inFront, isFile, isMine, kindOf, nameOf, openPreferences, PLAY } from "./tabs";

/** A stretch in a text, lines and columns counted from 0. */
export type Stretch = { from: { line: number; column: number }; to: { line: number; column: number } };
/** What somebody chose that is neither a shape nor words. A full path of a problem is that of a file outside the project. */
export type Chosen = { is: "frames"; layer: string; from: number; to: number } | { is: "files"; paths: string[] } | { is: "problem"; path: string; line: number | null; says: string };

const MOST_SHAPES = 5;
const MOST_LETTERS = 200;

// ---- words in a text ----

const marks = signal<Record<string, Stretch>>({});
type Selections = { anchor: Stretch["from"]; head: Stretch["from"] }[];
/** A text says what is selected in it. The newest selection counts, and a cursor alone is none. */
export function markWords(path: string, selections: Selections = []) {
  const last = selections.findLast(({ anchor: a, head: b }) => a.line !== b.line || a.column !== b.column);
  if (!last && !marks()[path]) return;
  marks.update(({ [path]: _, ...rest }) => {
    if (!last) return rest;
    const [a, b] = [last.anchor, last.head];
    const inOrder = a.line < b.line || (a.line === b.line && a.column <= b.column);
    return { ...rest, [path]: inOrder ? { from: a, to: b } : { from: b, to: a } };
  });
}

/** What is selected in a text. */
export const wordsAt = (path: string): Stretch | null => marks()[path] ?? null;

/** The selected words and their lines, counted from 1. */
function wordsIn(path: string) {
  const at = marks()[path];
  const text = textOf(path)?.text();
  if (!at || text === undefined) return null;
  const rows = text.split("\n").slice(at.from.line, at.to.line + 1);
  if (rows.length > at.to.line - at.from.line) rows[rows.length - 1] = rows.at(-1)!.slice(0, at.to.column);
  rows[0] = (rows[0] ?? "").slice(at.from.column);
  // Whole lines are often selected to the start of the next one.
  const last = at.to.column === 0 && at.to.line > at.from.line ? at.to.line : at.to.line + 1;
  const letters = [...rows.join(" ").replace(/\s+/g, " ").trim()];
  return { from: at.from.line + 1, to: last, says: letters.slice(0, MOST_LETTERS).join("") + (letters.length > MOST_LETTERS ? "…" : "") };
}

// ---- frames, files and problems ----

/** What is in front and selected in it. When this is another, what was chosen before it does not count any more. */
const page = computed(() => {
  const s = scene();
  return JSON.stringify([inFront(), s?.path, s?.frame, s?.layer, selection().map((x) => x.id), marks()[inFront() ?? ""]]);
});
const held = signal<{ what: Chosen; page: string } | null>(null);
/** Frames, files or a problem, while it is the last thing that was chosen. */
export const chosenNow = computed(() => (held()?.page === page() ? held()!.what : null));
export function choose(what: Chosen | null) {
  // Opening a file at a problem puts the cursor there, and what was selected in it goes.
  if (what?.is === "problem") markWords(inFront() ?? "");
  held.set(what && { what, page: page() });
}
effect(() => {
  // It does not come back when the same page is there again. Later, because it changes a signal itself.
  if (held() && !chosenNow()) setTimeout(() => !chosenNow() && held.set(null));
});

export const chosenFiles = computed(() => {
  const c = chosenNow();
  return c?.is === "files" ? c.paths : [];
});
/** Takes a file to those that are chosen, or out of them. */
export function alsoFile(path: string) {
  const front = inFront();
  const now = chosenFiles().length ? chosenFiles() : front && isFile(front) ? [front] : [];
  choose({ is: "files", paths: now.includes(path) ? now.filter((p) => p !== path) : [...now, path] });
}

// ---- in words ----

/** Lines are counted from 1, and 0 is not known. */
const atLine = (path: string, line: number | null) => (line ? `${path}, line ${line}` : path);
/** One of your own settings files lies outside the project. */
const placeOf = (key: string) => (isMine(key) ? `${list().folder}/${nameOf(key)}` : key);

function shapes(): string {
  const all = selection();
  const said = all.slice(0, MOST_SHAPES).map((s) => (s.name ? `"${s.name}" (${s.id})` : s.id)).join(", ");
  return all.length > MOST_SHAPES ? `${said} and ${all.length - MOST_SHAPES} more` : said;
}

function told(): string {
  const front = inFront();
  const c = chosenNow();
  if (c?.is === "files" && c.paths.length) return c.paths.join(", ");
  if (c?.is === "problem") return `${atLine(c.path, c.line)}: ${c.says}`;
  if (!front) return "";
  if (front === PLAY) {
    const { error, wrong, trouble, scene: from } = game();
    const first = error ?? wrong[0];
    if (first) return `${atLine(first.path || from, first.line)}: ${first.says}${!error && wrong.length > 1 ? ` And ${wrong.length - 1} more.` : ""}`;
    return trouble ? `${from}: ${trouble}` : from;
  }
  if (!isFile(front) && !isMine(front)) return "";
  const s = scene();
  if (isDrawing(kindOf(front)) && s?.path === front) {
    const layer = (id: string) => `layer ${s.layers.find((l) => l.id === id)?.name ?? id}`;
    if (c?.is === "frames") return `${front}, ${c.from === c.to ? `frame ${c.from}` : `frames ${c.from} to ${c.to}`}, ${layer(c.layer)}`;
    const at = `${front}, frame ${playing() ? playFrame() : s.frame}`;
    return s.selected ? `${at}, ${layer(s.layer)}: ${shapes()}` : at;
  }
  const words = wordsIn(front);
  if (!words) return placeOf(front);
  const lines = words.from === words.to ? `line ${words.from}` : `lines ${words.from} to ${words.to}`;
  return `${placeOf(front)}, ${lines}${words.says ? `: "${words.says}"` : ""}`;
}

/** What is in front and selected, in one line. The project's whole path is first, for an agent may run elsewhere. */
export function pointed(): string {
  const what = told().replace(/\s*\n\s*/g, " ");
  return [project()?.root, what].filter(Boolean).join(": ");
}

/** The footer says so for a moment. */
export const copied = signal(false);
let timer: ReturnType<typeof setTimeout> | undefined;
export async function copyForAi() {
  const text = pointed();
  if (!text) return;
  if ((await Clipboard.writeText(text)) === "failed") return tell("The clipboard did not take it. Try again.");
  copied.set(true);
  clearTimeout(timer);
  timer = setTimeout(() => copied.set(false), 2000);
}

// ---- the person's own agent ----

const RUN = "agent.run";
/** Starts the person's command in their terminal, or asks for it. */
export function openAgent() {
  if (!setting<string>(RUN)) openPreferences("Agents", RUN);
  else attempt(openTerminal);
}
