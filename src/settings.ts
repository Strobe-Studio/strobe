// The settings that count now, a signal for each, so that a view is drawn again only for its own. The files, and which
// value wins, are the engine's: crates/strobe-core/src/settings.rs.
import { batch, computed, type Signal, signal } from "nsh";
import { Studio } from "strobe-native";

/** What somebody wrote for a setting in one of the files. */
type Written = { value: unknown; line: number | null } | null;
/** A setting now. usual is what counts when nobody wrote anything, and in the name of your file it belongs in. */
export type Got = { value: unknown; from: "default" | "mine" | "project"; file: string | null; line: number | null; changed: boolean; usual: unknown; in: string; mine: Written; project: Written };
/** Something wrong in the files. path is the file's name, file the whole path. name is the setting or section it is about;
 * without one the whole file cannot be read. */
export type Mistake = { path: string; file: string; line: number | null; says: string; name: string | null; project: boolean };
export type SettingKind =
  | { is: "yesno" } | { is: "words" } | { is: "keys" } | { is: "number"; min: number; max: number; whole: boolean } | { is: "color"; none: boolean }
  | { is: "command" } | { is: "free" } | { is: "key" } | { is: "choice"; of: string[] } | { is: "part"; min: number; max: number } | { is: "size"; min: number; max: number };
/** One of the list. A * in its name is a name that people choose. scenes: each scene has its own. */
export type Entry = { name: string; about: string; kind: SettingKind; part: string; in: string; scenes: boolean; place: "mine" | "project" | "both" };
type List = { settings: Entry[]; /** Names that come with Strobe: layouts.Drawing. */ ours: string[]; /** Where your files lie. */ folder: string };
/** An entry of a slot. how says what it is, and good that nothing is wrong with it. texts are the values of several lines. */
export type Model = { name: string; how: "url" | "comfy" | "run" | null; good: boolean; texts: Record<string, string> };
export type Slot = { slot: string; entries: Model[] };
/** What came of a try. answer is what the service said last. */
export type Tried = { files: string[]; error: string | null; answer: string | null };
type Told = { settings: Record<string, Got>; wrong: Mistake[]; notes: Mistake[]; models: Slot[] };
export type Layout = { name: string; panel: "right" | "left" | "hidden"; width: number; show: "files" | "properties" | "both"; share: number; split: number | "none"; footer: boolean };

const alike = (a: unknown, b: unknown) => a === b || JSON.stringify(a) === JSON.stringify(b);
const signals = new Map<string, Signal<unknown>>();
let all: Record<string, Got> = {};
const everything = signal<Record<string, Got>>({}, { equals: alike });
/** All there is to know about one of them, or nothing when there is none of that name. */
export const got = (name: string): Got | undefined => everything()[name];
/** The list they are made from. */
export const list = signal<List>(JSON.parse(Studio.settingsList()) as List, { equals: alike });
/** What is wrong in any of the files, also the project's, which its check tells too. */
export const wrong = signal<Mistake[]>([], { equals: alike });
/** What is worth knowing and no mistake: a key that is not there yet, a model of the project that is not here. */
export const notes = signal<Mistake[]>([], { equals: alike });
/** What makes pictures, video and sound: every slot, with its entries. */
export const models = signal<Slot[]>([], { equals: alike });
/** The keys, by their settings: keys.example. */
export const keys = computed(() => Object.keys(everything()).filter((n) => n.startsWith("keys.")), { equals: alike });
/** What is wrong in your own files now. */
export const mistakes = computed(() => wrong().filter((m) => !m.project), { equals: alike });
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
  const { settings, wrong: bad, notes: said, models: slots } = JSON.parse(told) as Told;
  all = settings;
  batch(() => {
    for (const [name, s] of signals) s.set(settings[name]?.value);
    layouts.set(layoutsOf(settings));
    everything.set(settings);
    wrong.set(bad);
    notes.set(said);
    models.set(slots);
  });
}

/** Takes them all, at the start and when another project is open. */
export const readSettings = () => batch(() => {
  list.set(JSON.parse(Studio.settingsList()) as List);
  take(Studio.settings());
});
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

/** Writes a value into your file, or with here into the project's. It throws when that does not go. */
export const setSetting = (name: string, value: unknown, here = false) => take(Studio.setSetting(name, JSON.stringify(value), here));
/** Takes what was written out of your file, or the project's. */
export const putBack = (name: string, here = false) => take(Studio.setSetting(name, null, here));
/** Writes a value of several lines, as YAML. An empty one is taken out. */
export const setSettingText = (name: string, text: string) => take(Studio.setSettingText(name, text));
/** A name that people chose, as the engine has it in the name of a setting. */
export const quoted = (name: string) => (/[. ]/.test(name) ? `"${name}"` : name);
/** Takes out all that stands under a name that somebody chose, or gives it another. */
export const removeAll = (name: string) => take(Studio.renameSetting(name, null));
export const renameAll = (name: string, to: string) => take(Studio.renameSetting(name, to));
/** Asks a model for one small thing. This is a real request. */
export const tryModel = async (slot: string, name: string) => JSON.parse(await Studio.tryModel(slot, name)) as Tried;
export const stopTry = () => Studio.tryStop();
export const playFile = (full: string) => Studio.soundFile(full);

/** A layout as a setting. Its name may have spaces and dots. */
export const layoutPath = (name: string) => `layouts."${name}"`;
/** Whether a layout comes with Strobe. */
export const isOurs = (name: string) => list().ours.includes(`layouts.${name}`);
/** Whether something of a layout stands in your file. */
export const isLayoutWritten = (name: string) => Object.entries(everything()).some(([n, g]) => g.mine && LAYOUT.exec(n)?.slice(1, 3).includes(name));
/** Gives a layout another name, or takes it out of your file. */
export const renameLayout = (name: string, to: string) => take(Studio.renameSetting(layoutPath(name), to));
export const removeLayout = (name: string) => take(Studio.renameSetting(layoutPath(name), null));
/** Tells the engine which commands the window has. */
export const commandsOut = (lines: string) => Studio.commandsOut(lines);
/** The folder with your files, made when it is not there. */
export const settingsFolder = () => Studio.settingsFolder();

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
