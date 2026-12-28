// The settings that count now, a signal for each, so that a view is drawn again only for its own. The files, and which
// value wins, are the engine's: crates/strobe-core/src/settings.rs.
import { batch, type Signal, signal } from "nsh";
import { Studio } from "strobe-native";

type Got = { value: unknown; from: "default" | "mine" | "project"; file: string | null; line: number | null; changed: boolean };
/** Something wrong in your own files. path is the file's name, file the whole path. */
export type Mistake = { path: string; file: string; line: number | null; says: string };
type Told = { settings: Record<string, Got>; wrong: Mistake[] };
export type Layout = { name: string; panel: "right" | "left" | "hidden"; width: number; show: "files" | "properties" | "both"; share: number; split: number | "none"; footer: boolean };

const alike = (a: unknown, b: unknown) => a === b || JSON.stringify(a) === JSON.stringify(b);
const signals = new Map<string, Signal<unknown>>();
let all: Record<string, Got> = {};
/** What is wrong in your own files now. */
export const mistakes = signal<Mistake[]>([], { equals: alike });
/** The layouts there are: those that come with Strobe, then yours. */
export const layouts = signal<Layout[]>([], { equals: alike });

function signalOf(name: string) {
  if (!signals.has(name)) signals.set(name, signal<unknown>(all[name]?.value, { equals: alike }));
  return signals.get(name)!;
}
/** The value that counts. */
export const setting = <T>(name: string) => signalOf(name)() as T;
/** Whether somebody wrote it, though it may be the default. */
export const isWritten = (name: string) => (all[name]?.from ?? "default") !== "default";

const LAYOUT = /^layouts\.(?:"([^"]*)"|([^".]*))\.(\w+)$/;
function layoutsOf(of: Record<string, Got>) {
  const found = new Map<string, Record<string, unknown>>();
  for (const [name, { value }] of Object.entries(of)) {
    const part = LAYOUT.exec(name);
    if (!part) continue;
    const called = part[1] ?? part[2];
    if (!found.has(called)) found.set(called, { name: called });
    found.get(called)![part[3]] = value;
  }
  return [...found.values()] as Layout[];
}

function take(told: string) {
  const { settings, wrong } = JSON.parse(told) as Told;
  all = settings;
  batch(() => {
    for (const [name, s] of signals) s.set(settings[name]?.value);
    layouts.set(layoutsOf(settings));
    mistakes.set(wrong);
  });
}

/** Takes them all, at the start and when another project is open. */
export const readSettings = () => take(Studio.settings());
readSettings();

/** Takes what was changed in the files. The engine takes a file when it looked the same twice, so it is asked twice. */
export function lookAtSettings() {
  const look = () => {
    const told = Studio.settingsNew();
    if (told) take(told);
  };
  look();
  setTimeout(look, 150);
}

/** Writes a value into your file. It throws when that does not go. */
export const setSetting = (name: string, value: unknown) => take(Studio.setSetting(name, JSON.stringify(value), false));

const said = new Set<string>();
export const wordsOf = (m: Mistake) => `${m.path}${m.line ? `:${m.line}` : ""}: ${m.says}`;
/** A mistake nobody was told yet. One that was mended and made again is told again. */
export function nextMistake(): Mistake | undefined {
  const now = mistakes();
  for (const words of said) if (!now.some((m) => wordsOf(m) === words)) said.delete(words);
  const next = now.find((m) => !said.has(wordsOf(m)));
  if (next) said.add(wordsOf(next));
  return next;
}
