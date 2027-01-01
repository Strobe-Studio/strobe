// Everything the menu, the finder and the keyboard can do. Only what works today is listed.
import { cleanup, computed, effect, type KeyBindingOptions, keymap, signal } from "nsh";
import { exporting } from "./export";
import { below, gameKeys, showBelow } from "./game";
import { askMap, editMap, editorOf, endFrom, mapCloser, mapFurther, mapInFront, saveEditors } from "./map.ts";
import { box, canNote, closeBox, noteHere } from "./notes.ts";
import { copyForAi, openAgent, pointed } from "./point";
import { actual, closer, fit, further, noPicture } from "./picture";
import { commandsOut, got, layouts, list } from "./settings";
import { attempt, captionsOn, looping, playing, project, run, saveAll, scene } from "./studio";
import {
  canReopen, closeFront, finderOn, focusMode, inFront, keysOn, menuOn, naming, NOTES, open, openPreferences, panelOn, panes, pickLayout, pickProject, playable, quit, remember, reopen, split, stageOn, step, toggleGame, toggleSplit, togglePlay, PLAY, gameScene,
} from "./tabs";
import { TOOLS } from "./tools";

export type Command = {
  id: string; menu: "File" | "Edit" | "View" | "Insert" | "Help" | "Tools" | "Layouts"; /** What a menu says, when it is less. */ short?: string;
  /** What does the same without the window: an editing command (edit:undo), a command of strobe (tool:add) or a setting
   * (setting:playback.loop). "window" when it is about the window alone. What opens a dialog has one of the others. */
  outside: `${"edit" | "tool" | "setting"}:${string}` | "window";
  /** The keys it comes with. Which it has now says keysOf. */
  keys?: string; also?: string; repeat?: boolean; off?: () => boolean; /** A line above it in the menu. */ line?: boolean; run: () => void;
} & ({ label: string } | { label: () => string; /** What it is called where it must not change. */ name: string });
export const MENUS = ["File", "Edit", "View", "Insert", "Help"] as const;

const noScene = () => !stageOn();
const noProject = () => !playable() && !inFront() && !scene();
/** For what works on a picture and on a map. */
const noView = () => noPicture() && !mapInFront();
const inView = (map: (path: string) => void, picture: () => void) => () => (mapInFront() ? map(mapInFront()!) : picture());
const go = (by: number) => run({ do: "set_frame", frame: Math.max(1, (scene()?.frame ?? 1) + by) });

// ---- the map's clipboard ----
// The stamp in hand lives in the engine's editor of the map in front. These work on it; the map's own keys turn it and
// flip it where the canvas is (map.tsx), for the canvas has the focus then.
const mapPath = () => mapInFront();
const hasHand = () => { const path = mapPath(); return !!path && !!editorOf(path)?.hand; };
const hasSelection = () => { const path = mapPath(); return !!path && !!editorOf(path)?.selection; };
const mapCopy = () => { const path = mapPath(); if (path) editMap(path, { do: "copy" }); };
const mapCut = () => { const path = mapPath(); if (path) editMap(path, { do: "cut" }); };
/** Takes the stamp in hand up so it follows the pointer: a press puts it down, and again. */
const mapPaste = () => { const path = mapPath(); if (path) editMap(path, { do: "tool", tool: "stamp" }); };
/** Lets go of the stamp in hand, when there is one. True when it did. */
const mapDrop = () => { const path = mapPath(); if (path && editorOf(path)?.hand) { editMap(path, { do: "drop" }); return true } return false; };

export const COMMANDS: Command[] = [
  { id: "new-doc", outside: "tool:add", label: "New document", menu: "File", run: () => naming.set("doc") },
  { id: "new-scene", outside: "tool:add", label: "New scene", menu: "File", run: () => naming.set("scene") },
  { id: "open-project", outside: "tool:window", label: "Open project", menu: "File", keys: "mod+o", line: true, run: () => void pickProject(false) },
  { id: "new-project", outside: "tool:new", label: "New project", menu: "File", run: () => void pickProject(true) },
  { id: "save", outside: "edit:save", label: "Save now", menu: "File", keys: "mod+s", line: true, run: () => { saveAll(); saveEditors(); } },
  { id: "open-agent", outside: "window", label: "Open my agent", menu: "File", line: true, off: () => !project(), run: openAgent },
  { id: "export-mp4", outside: "tool:export", label: "Export a video", menu: "File", keys: "mod+shift+e", line: true, off: () => !playable(), run: () => exporting.set("mp4") },
  { id: "export-png", outside: "tool:export", label: "Export this frame as a picture", menu: "File", off: () => !playable(), run: () => exporting.set("png") },
  { id: "close", outside: "window", label: "Close tab", menu: "File", keys: "mod+w", line: true, off: () => !inFront() && !split(), run: closeFront },
  { id: "reopen", outside: "window", label: "Open closed tab", menu: "File", keys: "mod+shift+t", off: () => !canReopen(), run: reopen },
  { id: "quit", outside: "window", label: "Quit", menu: "File", line: true, run: quit },

  { id: "undo", outside: "edit:undo", label: "Undo", menu: "Edit", keys: "mod+z", off: () => noScene() || !scene()?.canUndo, run: () => run({ do: "undo" }) },
  { id: "redo", outside: "edit:redo", label: "Redo", menu: "Edit", keys: "mod+shift+z", also: "mod+y", off: () => noScene() || !scene()?.canRedo, run: () => run({ do: "redo" }) },
  { id: "front", outside: "edit:order", label: "Bring to front", menu: "Edit", line: true, off: () => noScene() || !scene()?.selected, run: () => run({ do: "order", front: true }) },
  { id: "back", outside: "edit:order", label: "Send to back", menu: "Edit", off: () => noScene() || !scene()?.selected, run: () => run({ do: "order", front: false }) },
  { id: "delete", outside: "edit:delete", label: "Delete", menu: "Edit", keys: "delete", also: "backspace", off: () => noScene() || !scene()?.selected, run: () => run({ do: "delete" }) },
  { id: "copy-for-ai", outside: "window", label: "Copy for AI", menu: "Edit", keys: "mod+shift+c", line: true, off: () => !pointed(), run: () => void copyForAi() },
  { id: "copy-map", outside: "window", label: "Copy", menu: "Edit", keys: "mod+c", off: () => !hasSelection(), run: mapCopy },
  { id: "cut-map", outside: "window", label: "Cut", menu: "Edit", keys: "mod+x", off: () => !hasSelection(), run: mapCut },
  { id: "paste-map", outside: "window", label: "Paste", menu: "Edit", keys: "mod+v", off: () => !hasHand(), run: mapPaste },
  { id: "save-stamp", outside: "window", label: "Save as stamp", menu: "Edit", off: () => !hasHand(), run: () => naming.set("stamp") },
  { id: "preferences", outside: "window", label: "Preferences", menu: "Edit", keys: "mod+,", line: true, run: () => openPreferences() },

  { id: "find", outside: "tool:files", label: "Find a file or a command", menu: "View", keys: "mod+k", run: () => finderOn.update((on) => !on) },
  { id: "panel", outside: "window", label: () => (panelOn() ? "Hide the panel" : "Show the panel"), name: "Show or hide the panel", menu: "View", keys: "mod+b", line: true, run: () => (panelOn.update((on) => !on), remember()) },
  { id: "focus", outside: "window", label: () => (focusMode() ? "Show everything" : "Only the page"), name: "Only the page", menu: "View", keys: "mod+.", run: () => focusMode.update((on) => !on) },
  { id: "split", outside: "window", label: () => (split() ? "Close the split" : "Split"), name: "Split", menu: "View", keys: "mod+\\", run: toggleSplit },
  { id: "closer", outside: "window", label: "Closer", menu: "View", keys: "mod+plus", repeat: true, line: true, off: noView, run: inView(mapCloser, closer) },
  { id: "further", outside: "window", label: "Further", menu: "View", keys: "mod+minus", repeat: true, off: noView, run: inView(mapFurther, further) },
  { id: "fit", outside: "window", label: () => (mapInFront() ? "Show the whole map" : "Fit the picture"), name: "Fit the picture", menu: "View", keys: "mod+0", also: "0", off: noView, run: inView((path) => askMap(path, { do: "whole" }), fit) },
  { id: "actual", outside: "window", label: "Actual size", menu: "View", keys: "mod+1", off: noView, run: inView((path) => askMap(path, { do: "own" }), actual) },
  { id: "next", outside: "window", label: "Next tab", menu: "View", keys: "ctrl+tab", line: true, off: () => panes().every((p) => p.tabs.length < 2), run: () => step(1) },
  { id: "previous", outside: "window", label: "Previous tab", menu: "View", keys: "ctrl+shift+tab", off: () => panes().every((p) => p.tabs.length < 2), run: () => step(-1) },
  { id: "game", outside: "window", label: () => (inFront() === PLAY ? "Stop" : "Play"), name: "Play", menu: "View", keys: "mod+enter", line: true, off: () => !gameScene() && inFront() !== PLAY, run: toggleGame },
  { id: "play", outside: "window", label: () => (playing() ? "Stop the timeline" : "Play the timeline"), name: "Play the timeline", menu: "View", keys: "space", off: noScene, run: togglePlay },
  { id: "console", outside: "window", label: () => (below() === "console" ? "Hide the console" : "Show the console"), name: "Show or hide the console", menu: "View", run: () => showBelow("console") },
  { id: "notes", outside: "window", label: "Notes", menu: "View", off: () => !project(), run: () => open(NOTES) },
  { id: "captions", outside: "setting:playback.captions", label: () => (captionsOn() ? "Hide captions" : "Show captions"), name: "Show or hide captions", menu: "View", off: () => noScene() || !scene()?.captions.length, run: () => captionsOn.update((on) => !on) },
  { id: "left", outside: "edit:set_frame", label: "One frame back", menu: "View", keys: "left", repeat: true, off: noScene, run: () => go(-1) },
  { id: "right", outside: "edit:set_frame", label: "One frame on", menu: "View", keys: "right", repeat: true, off: noScene, run: () => go(1) },

  { id: "first", outside: "edit:set_frame", label: "First frame", menu: "View", keys: "home", off: noScene, run: () => run({ do: "set_frame", frame: 1 }) },
  { id: "last", outside: "edit:set_frame", label: "Last frame", menu: "View", keys: "end", off: noScene, run: () => run({ do: "set_frame", frame: scene()!.length }) },
  { id: "loop", outside: "setting:playback.loop", label: () => (looping() ? "Play once" : "Play in a loop"), name: "Play in a loop", menu: "View", off: noScene, run: () => (looping.update((on) => !on), remember()) },

  { id: "key", outside: "edit:add_key", label: "Keyframe", menu: "Insert", keys: "k", off: () => noScene() || !!scene()?.onKey, run: () => run({ do: "add_key" }) },
  { id: "blank", outside: "edit:add_key", label: "Empty keyframe", menu: "Insert", keys: "shift+k", off: () => noScene() || !!scene()?.onKey, run: () => run({ do: "add_key", empty: true }) },
  { id: "unkey", outside: "edit:remove_key", label: "Remove the keyframe", menu: "Insert", off: () => noScene() || !scene()?.onKey, run: () => run({ do: "remove_key" }) },
  { id: "more", outside: "edit:add_frames", label: "More frames", menu: "Insert", keys: ".", repeat: true, line: true, off: noScene, run: () => run({ do: "add_frames" }) },
  { id: "fewer", outside: "edit:remove_frames", label: "Fewer frames", menu: "Insert", keys: ",", repeat: true, off: noScene, run: () => run({ do: "remove_frames" }) },
  { id: "layer", outside: "edit:add_layer", label: "Layer", menu: "Insert", line: true, off: noScene, run: () => run({ do: "add_layer" }) },

  { id: "note", outside: "tool:notes", label: "Note", menu: "Insert", keys: "mod+shift+m", line: true, off: () => !canNote(), run: noteHere },

  { id: "keys", outside: "tool:settings", label: "Keyboard shortcuts", menu: "Help", run: () => keysOn.set(true) },
  // The scene's tools are off while a map is in front, so the map's own tools take their keys (R and N above all).
  ...TOOLS.map((t): Command => ({ id: t.id, outside: "edit:tool", label: `${t.label} tool`, menu: "Tools", keys: t.key, off: () => noScene() || !!mapInFront(), run: () => run({ do: "tool", tool: t.id }) })),
];

const SAVE_LAYOUT: Command = { id: "save-layout", outside: "tool:settings", label: "Save this layout", menu: "View", off: () => !project(), run: () => naming.set("layout") };
/** Those that are always there. Only they can have keys. */
export const FIXED = [...COMMANDS, SAVE_LAYOUT];

/** As many layouts as the menu shows. The finder has them all. */
const MOST = 9;
/** The layouts, worked out from the settings, and a way to save one. */
export const LAYOUTS = computed((): Command[] => [
  ...layouts().map(({ name }, i): Command => ({ id: `layout:${name}`, outside: "window", label: `Layout: ${name}`, short: name, menu: i < MOST ? "View" : "Layouts", line: !i, off: () => !project(), run: () => pickLayout(name) })),
  SAVE_LAYOUT,
]);
export const everyCommand = () => [...COMMANDS, ...LAYOUTS()];

export const labelOf = (c: Command) => (typeof c.label === "string" ? c.label : c.label());
/** What it is called in a list of all of them. */
export const calledOf = (c: Command) => (typeof c.label === "string" ? c.label : (c as { name: string }).name);
export const command = (id: string) => COMMANDS.find((c) => c.id === id)!;

// ---- keys ----

/** The name of the setting with a command's keys. */
export const keysSetting = (id: string) => `shortcuts.${id}`;
/** In the settings Ctrl is written, and on a Mac it means Cmd. */
const asWritten = (keys: string) => keys.replace(/\bmod\b/, "ctrl");
export const asBound = (keys: string) => keys.replace(/\bctrl\b/, "mod");
/** Keys from a setting: one, several or none. */
export const strokesOf = (value: unknown) => (Array.isArray(value) ? (value as string[]) : typeof value === "string" && value !== "none" ? [value] : []);
/** The keys of a command as they are now. */
export function keysOf(id: string): string[] {
  const now = got(keysSetting(id));
  if (now && now.from !== "default") return strokesOf(now.value).map(asBound);
  const c = FIXED.find((x) => x.id === id);
  return [c?.keys, c?.also].filter((k) => k !== undefined);
}
/** The one that menus and tooltips show. */
export const keyOf = (id: string): string | undefined => keysOf(id)[0];

/** The setting whose keys are being pressed anew. Meanwhile no shortcut does anything. */
export const recording = signal<string | null>(null);

/** Everything that has keys: the setting, what it is called and what it has, as it is written there. */
const allKeys = () => [
  ...FIXED.map((c) => ({ name: keysSetting(c.id), called: calledOf(c), keys: keysOf(c.id).map(asWritten) })),
  ...list().settings.filter((s) => s.kind.is === "keys" && !s.name.includes("*")).map((s) => ({ name: s.name, called: s.about.replace(/\.$/, ""), keys: strokesOf(got(s.name)?.value) })),
];
/** Who else has these keys. */
export const whoHas = (keys: string, but: string) => allKeys().find((x) => x.name !== but && x.keys.includes(keys));

/** Tells the engine which commands there are, for the copy in crates/strobe-core/src/window.json. */
export function tellCommands() {
  const lines = FIXED.map((c) => {
    const keys = [c.keys, c.also].filter((k) => k !== undefined).map(asWritten);
    return JSON.stringify({ id: c.id, label: calledOf(c), menu: c.menu, keys: keys.length > 1 ? keys : (keys[0] ?? "none"), outside: c.outside });
  });
  attempt(() => commandsOut(`[\n${lines.map((l) => `  ${l}`).join(",\n")}\n]\n`));
}


/** Binds a key that the game takes while it has the keys. */
function bindBesideGame(keys: string, act: () => void, options: KeyBindingOptions) {
  effect(() => {
    // Over a map, Space is held to move it.
    if (!gameKeys() && !(keys === "space" && mapInFront())) cleanup(keymap.bind(keys, act, options));
  });
}

/** What a text does with these keys itself. */
const OF_TEXT = /^mod\+(shift\+z|[zyacxv])$/;
function bind(id: string, strokes: string[]) {
  const c = FIXED.find((x) => x.id === id)!;
  const act = () => !c.off?.() && c.run();
  for (const keys of strokes) {
    const held = /\b(mod|ctrl)\+/.test(keys);
    const plain = !/\b(mod|ctrl|alt)\+/.test(keys) || OF_TEXT.test(keys) || id === "undo" || id === "redo";
    const options = plain ? ({ when: "notEditing", repeat: c.repeat, overFocused: keys === "space" ? "pointer" : false } as const) : ({ when: "always", repeat: c.repeat, overFocused: true } as const);
    // Some keys belong to the system, and which ones is not the same everywhere.
    attempt(() => (held ? cleanup(keymap.bind(keys, act, options)) : bindBesideGame(keys, act, options)));
  }
}
/** Every command with keys. Of two with the same, the one bound last has them: the one somebody wrote. */
const bound = computed(
  () => FIXED.map((c) => ({ id: c.id, keys: keysOf(c.id), own: (got(keysSetting(c.id))?.from ?? "default") !== "default" })).filter((c) => c.keys.length).sort((a, b) => Number(a.own) - Number(b.own)),
  { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) },
);

/** Listens to every shortcut. Plain letters and Undo are left to a text that is being written, and all keys without Ctrl or
 * Cmd to a game that has the keys. */
export function bindKeys() {
  effect(() => {
    if (recording()) return;
    // This hears the key before a dialog does, so it closes the two that have no field with the cursor in it.
    bindBesideGame("escape", leave, { when: "notEditing" });
    for (const c of bound()) bind(c.id, c.keys);
  });
}
const leave = () => (box() ? closeBox() : keysOn() ? keysOn.set(false) : exporting() ? exporting.set(null) : menuOn() ? menuOn.set(false) : mapDrop() ? undefined : endFrom() ? undefined : focusMode() ? focusMode.set(false) : stageOn() && run({ do: "select", ids: [] }));
