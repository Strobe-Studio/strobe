// Everything the menu, the finder and the keyboard can do. Only what works today is listed.
import { cleanup, computed, effect, type KeyBindingOptions, keymap } from "nsh";
import { exporting } from "./export";
import { below, gameKeys, showBelow } from "./game";
import { actual, closer, fit, further, noPicture } from "./picture";
import { layouts } from "./settings";
import { captionsOn, looping, playing, project, run, saveAll, scene } from "./studio";
import {
  canReopen, closeFront, finderOn, focusMode, inFront, keysOn, menuOn, naming, panelOn, panes, pickLayout, pickProject, playable, quit, remember, reopen, split, stageOn, step, toggleGame, toggleSplit, togglePlay, PLAY, gameScene,
} from "./tabs";
import { TOOLS } from "./tools";

export type Command = {
  id: string; label: string | (() => string); menu: "File" | "Edit" | "View" | "Insert" | "Help" | "Tools" | "Layouts"; /** What a menu says, when it is less. */ short?: string;
  keys?: string; also?: string; repeat?: boolean; off?: () => boolean; /** A line above it in the menu. */ line?: boolean; run: () => void;
};
export const MENUS = ["File", "Edit", "View", "Insert", "Help"] as const;

const noScene = () => !stageOn();
const noProject = () => !playable() && !inFront() && !scene();
const go = (by: number) => run({ do: "set_frame", frame: Math.max(1, (scene()?.frame ?? 1) + by) });

export const COMMANDS: Command[] = [
  { id: "new-doc", label: "New document", menu: "File", run: () => naming.set("doc") },
  { id: "new-scene", label: "New scene", menu: "File", run: () => naming.set("scene") },
  { id: "open-project", label: "Open project", menu: "File", keys: "mod+o", line: true, run: () => void pickProject(false) },
  { id: "new-project", label: "New project", menu: "File", run: () => void pickProject(true) },
  { id: "save", label: "Save now", menu: "File", keys: "mod+s", line: true, run: saveAll },
  { id: "export-mp4", label: "Export a video", menu: "File", keys: "mod+shift+e", line: true, off: () => !playable(), run: () => exporting.set("mp4") },
  { id: "export-png", label: "Export this frame as a picture", menu: "File", off: () => !playable(), run: () => exporting.set("png") },
  { id: "close", label: "Close tab", menu: "File", keys: "mod+w", line: true, off: () => !inFront() && !split(), run: closeFront },
  { id: "reopen", label: "Open closed tab", menu: "File", keys: "mod+shift+t", off: () => !canReopen(), run: reopen },
  { id: "quit", label: "Quit", menu: "File", line: true, run: quit },

  { id: "undo", label: "Undo", menu: "Edit", keys: "mod+z", off: () => noScene() || !scene()?.canUndo, run: () => run({ do: "undo" }) },
  { id: "redo", label: "Redo", menu: "Edit", keys: "mod+shift+z", also: "mod+y", off: () => noScene() || !scene()?.canRedo, run: () => run({ do: "redo" }) },
  { id: "front", label: "Bring to front", menu: "Edit", line: true, off: () => noScene() || !scene()?.selected, run: () => run({ do: "order", front: true }) },
  { id: "back", label: "Send to back", menu: "Edit", off: () => noScene() || !scene()?.selected, run: () => run({ do: "order", front: false }) },
  { id: "delete", label: "Delete", menu: "Edit", keys: "delete", also: "backspace", off: () => noScene() || !scene()?.selected, run: () => run({ do: "delete" }) },

  { id: "find", label: "Find a file or a command", menu: "View", keys: "mod+k", run: () => finderOn.update((on) => !on) },
  { id: "panel", label: () => (panelOn() ? "Hide the panel" : "Show the panel"), menu: "View", keys: "mod+b", line: true, run: () => (panelOn.update((on) => !on), remember()) },
  { id: "focus", label: () => (focusMode() ? "Show everything" : "Only the page"), menu: "View", keys: "mod+.", run: () => focusMode.update((on) => !on) },
  { id: "split", label: () => (split() ? "Close the split" : "Split"), menu: "View", keys: "mod+\\", run: toggleSplit },
  { id: "closer", label: "Closer", menu: "View", keys: "mod+plus", also: "mod+=", repeat: true, line: true, off: noPicture, run: closer },
  { id: "further", label: "Further", menu: "View", keys: "mod+minus", also: "mod+-", repeat: true, off: noPicture, run: further },
  { id: "fit", label: "Fit the picture", menu: "View", keys: "mod+0", off: noPicture, run: fit },
  { id: "actual", label: "Actual size", menu: "View", keys: "mod+1", off: noPicture, run: actual },
  { id: "next", label: "Next tab", menu: "View", keys: "ctrl+tab", line: true, off: () => panes().every((p) => p.tabs.length < 2), run: () => step(1) },
  { id: "previous", label: "Previous tab", menu: "View", keys: "ctrl+shift+tab", off: () => panes().every((p) => p.tabs.length < 2), run: () => step(-1) },
  { id: "game", label: () => (inFront() === PLAY ? "Stop" : "Play"), menu: "View", keys: "mod+enter", line: true, off: () => !gameScene() && inFront() !== PLAY, run: toggleGame },
  { id: "play", label: () => (playing() ? "Stop the timeline" : "Play the timeline"), menu: "View", keys: "space", off: noScene, run: togglePlay },
  { id: "console", label: () => (below() === "console" ? "Hide the console" : "Show the console"), menu: "View", run: () => showBelow("console") },
  { id: "captions", label: () => (captionsOn() ? "Hide captions" : "Show captions"), menu: "View", off: () => noScene() || !scene()?.captions.length, run: () => captionsOn.update((on) => !on) },
  { id: "left", label: "One frame back", menu: "View", keys: "left", repeat: true, off: noScene, run: () => go(-1) },
  { id: "right", label: "One frame on", menu: "View", keys: "right", repeat: true, off: noScene, run: () => go(1) },

  { id: "first", label: "First frame", menu: "View", keys: "home", off: noScene, run: () => run({ do: "set_frame", frame: 1 }) },
  { id: "last", label: "Last frame", menu: "View", keys: "end", off: noScene, run: () => run({ do: "set_frame", frame: scene()!.length }) },
  { id: "loop", label: () => (looping() ? "Play once" : "Play in a loop"), menu: "View", off: noScene, run: () => (looping.update((on) => !on), remember()) },

  { id: "key", label: "Keyframe", menu: "Insert", keys: "k", off: () => noScene() || !!scene()?.onKey, run: () => run({ do: "add_key" }) },
  { id: "blank", label: "Empty keyframe", menu: "Insert", keys: "shift+k", off: () => noScene() || !!scene()?.onKey, run: () => run({ do: "add_key", empty: true }) },
  { id: "unkey", label: "Remove the keyframe", menu: "Insert", off: () => noScene() || !scene()?.onKey, run: () => run({ do: "remove_key" }) },
  { id: "more", label: "More frames", menu: "Insert", keys: ".", repeat: true, line: true, off: noScene, run: () => run({ do: "add_frames" }) },
  { id: "fewer", label: "Fewer frames", menu: "Insert", keys: ",", repeat: true, off: noScene, run: () => run({ do: "remove_frames" }) },
  { id: "layer", label: "Layer", menu: "Insert", line: true, off: noScene, run: () => run({ do: "add_layer" }) },

  { id: "keys", label: "Keyboard shortcuts", menu: "Help", run: () => keysOn.set(true) },
  ...TOOLS.map((t): Command => ({ id: t.id, label: `${t.label} tool`, menu: "Tools", keys: t.key, off: noScene, run: () => run({ do: "tool", tool: t.id }) })),
];

/** As many layouts as the menu shows. The finder has them all. */
const MOST = 9;
/** The layouts, worked out from the settings, and a way to save one. */
export const LAYOUTS = computed((): Command[] => [
  ...layouts().map(({ name }, i): Command => ({ id: `layout:${name}`, label: `Layout: ${name}`, short: name, menu: i < MOST ? "View" : "Layouts", line: !i, off: () => !project(), run: () => pickLayout(name) })),
  { id: "save-layout", label: "Save this layout", menu: "View", off: () => !project(), run: () => naming.set("layout") },
]);
export const everyCommand = () => [...COMMANDS, ...LAYOUTS()];

export const labelOf = (c: Command) => (typeof c.label === "string" ? c.label : c.label());
export const command = (id: string) => COMMANDS.find((c) => c.id === id)!;

/** Binds a key that the game takes while it has the keys. */
function bindBesideGame(keys: string, act: () => void, options: KeyBindingOptions) {
  effect(() => {
    if (!gameKeys()) cleanup(keymap.bind(keys, act, options));
  });
}

function bind(c: Command) {
  const act = () => !c.off?.() && c.run();
  const plain = !c.keys?.includes("+") || c.id === "undo" || c.id === "redo" || c.id === "blank";
  const options = plain ? ({ when: "notEditing", repeat: c.repeat, overFocused: c.keys === "space" ? "pointer" : false } as const) : ({ when: "always", overFocused: true } as const);
  for (const keys of [c.keys, c.also]) if (keys) /\b(mod|ctrl)\+/.test(keys) ? cleanup(keymap.bind(keys, act, options)) : bindBesideGame(keys, act, options);
}

/** Listens to every shortcut. Plain letters and Undo are left to a text that is being written, and all keys without Ctrl or
 * Cmd to a game that has the keys. */
export function bindKeys() {
  COMMANDS.forEach(bind);
  effect(() => LAYOUTS().forEach(bind));
  // This hears the key before a dialog does, so it closes the two that have no field with the cursor in it.
  bindBesideGame("escape", () => (keysOn() ? keysOn.set(false) : exporting() ? exporting.set(null) : menuOn() ? menuOn.set(false) : focusMode() ? focusMode.set(false) : stageOn() && run({ do: "select", ids: [] })), { when: "notEditing" });
}
