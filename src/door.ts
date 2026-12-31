// What an agent asks the open window, and doing it. The port and the secret word are in ext/strobe-native/src/door.rs, and
// the command that asks is crates/strobe-cli/src/window.rs.
import { type StudioModule, Studio } from "strobe-native";
import { calledOf, everyCommand } from "./commands";
import { game } from "./game";
import { lookAtMaps } from "./map.ts";
import { pointed } from "./point";
import { type Layout, layouts } from "./settings";
import { isDrawing, job, lookOutside, message, playFrame, playing, play as playTimeline, project, refreshFiles, run, saveAll, scene, selection as selected, stop, unsaved } from "./studio";
import { close, fitPanel, focusMode, focused, inFront, isFile, isMine, kindOf, layoutNow, lookAtOwn, move, moveToSide, NOTES, open, openAt, openPreferences, openProject, panes, pickLayout, PLAY, PREFERENCES, quit, settled, showLayout, split, stageOn } from "./tabs";

/**
 * What does the same as each call into the engine, without the window: an editing command (edit:select), a command of strobe
 * (tool:add), one that is only in the shell (shell:play) or a setting (setting:sound.on, or tool:settings for all of them).
 * "window": it is about the window alone, and strobe window does it. "asks": it changes nothing. "own": the window keeps its
 * own things with it. "test": only tests call it. A new call without a line here does not get through nsh check.
 */
export const CALLS: Record<keyof StudioModule, string> = {
  startup: "asks",
  open: "tool:window",
  create: "tool:new",
  settings: "tool:settings",
  settingsNew: "asks",
  setSetting: "tool:settings",
  renameSetting: "tool:settings",
  setSettingText: "tool:settings",
  tryModel: "tool:settings",
  tryStop: "own",
  soundFile: "window",
  testService: "test",
  settingsList: "tool:settings",
  settingsFolder: "tool:settings",
  commandsOut: "test",
  remember: "own",
  remembered: "asks",
  rememberNow: "own",
  testing: "asks",
  useState: "test",
  testFiles: "test",
  testWrite: "test",
  testList: "test",
  testDoor: "test",
  files: "tool:files",
  read: "tool:read",
  write: "tool:write",
  stamp: "tool:read",
  info: "asks",
  sceneSize: "tool:look",
  sceneBlank: "tool:look",
  table: "asks",
  mapOpen: "tool:map",
  mapNew: "asks",
  mapDo: "tool:map",
  mapAt: "asks",
  mapClose: "own",
  mapEditOpen: "tool:map",
  mapEditState: "tool:map",
  mapEditDo: "tool:map",
  mapEditClose: "own",
  addDoc: "tool:add",
  addScene: "tool:add",
  openScene: "window",
  closeScene: "window",
  run: "tool:change",
  check: "tool:check",
  exportStart: "tool:export",
  exportState: "asks",
  exportCancel: "own",
  sound: "window",
  silence: "window",
  gameStart: "shell:play",
  gameDo: "shell:play",
  gameInput: "shell:play",
  gameState: "shell:play",
  hasSaves: "tool:saves",
  forgetSaves: "tool:saves",
  selection: "tool:window",
  notesNew: "tool:notes",
  noteFind: "asks",
  noteAdd: "tool:notes",
  noteSay: "tool:notes",
  noteDone: "tool:notes",
  stageFit: "asks",
  openAgent: "window",
  asked: "own",
  answer: "own",
  closeDoor: "setting:outside.window",
  stagePicture: "tool:picture",
  windowPicture: "tool:window",
  connect: "shell:mcp",
  skills: "tool:skill",
  doctor: "tool:doctor",
  installSkill: "tool:skill",
  historyLook: "tool:history",
  putBack: "tool:history",
  refresh: "tool:look",
};

/** What was asked. Its fields were looked at before it came here. */
type Ask = {
  /** The number to answer to. */ ask: number; /** For run. */ id?: string;
  do: string; in?: string; path?: string; line?: number; side?: "left" | "right"; folder?: string; frame?: number; ids?: string[]; name?: string;
  commands?: { do: string; [key: string]: unknown }[]; of?: "stage" | "window"; out?: string;
} & Partial<Omit<Layout, "name">>;

/** What goes wrong for the caller. The window shows nothing of it. */
class Wrong extends Error {
  constructor(readonly code: string, says: string, readonly hint: string | null = null) {
    super(says);
  }
}

const later = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));
const words = (e: unknown) => (e instanceof Error ? e.message : String(e));
/** The Play tab has a name of its own outside, like the Preferences. */
const PLAYED = "strobe:play";
const outsideName = (tab: string) => (tab === PLAY ? PLAYED : tab);
const list = (names: string[]) => (names.length < 2 ? (names[0] ?? "none") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);
const selection = () => selected().map((s) => s.id);

function state() {
  const [p, s] = [project(), scene()];
  return {
    project: p && { name: p.name, folder: p.root },
    front: inFront() && outsideName(inFront()!),
    side: split() ? (focused() ? "right" : "left") : null,
    sides: panes().map((x) => ({ tabs: x.tabs.map(outsideName), front: x.on && outsideName(x.on) })),
    scene: s && stageOn() ? { path: s.path, frame: playing() ? playFrame() : s.frame, length: s.length, layer: s.layer, selected: selection() } : null,
    /** What Copy for AI copies now. */
    pointed: pointed() || null,
    playing: playing() ? "timeline" : game().on ? "game" : null,
    layout: { ...layoutNow(), only: focusMode() },
    unsaved: unsaved(),
    message: message()?.text ?? null,
  };
}

/** Does something that tells the person when it goes wrong, and tells the caller in their place. */
function quietly<T>(code: string, work: () => T, worked: (done: T) => boolean): T {
  const before = message();
  const done = work();
  if (worked(done)) return done;
  const says = message() === before ? "It did not work." : (message()?.text ?? "It did not work.");
  message.set(before);
  throw new Wrong(code, says);
}

/** While the person drags something on the stage, nothing may move under their hand. */
async function handsOff(ms = 0) {
  for (const until = Date.now() + ms; scene()?.dragging; await later(30)) if (Date.now() >= until) throw new Wrong("busy", "The person is dragging something on the stage right now.", "Try again in a moment.");
}

/** A path as the window has it: whole ones may lead into the project. */
function pathOf(path: string): string {
  if (path === PLAYED) return PLAY;
  const root = project()?.root;
  const own = root && path.startsWith(`${root}/`) ? path.slice(root.length + 1) : path;
  return own.replace(/^\.\//, "");
}

/** Makes sure that a file is there to be opened. */
function there(path: string): string {
  const key = pathOf(path);
  if (key === PREFERENCES || isMine(key)) return key;
  if (!project()) throw new Wrong("no-project", "No project is open in the window.", "strobe window project <folder> opens one.");
  if (key === NOTES) return key;
  const has = () => project()!.files.some((f) => f.path === key);
  // It may have been made a moment ago.
  if (!has()) refreshFiles();
  if (!has()) throw new Wrong("no-file", key === PLAY ? "The game is not opened by its tab." : `There is no ${path} in the project.`, key === PLAY ? "strobe window run game starts it." : "See: strobe files");
  return key;
}

function show(path: string, line?: number, side?: "left" | "right") {
  const key = there(path);
  const isThere = () => panes().some((p) => p.on === key);
  quietly("failed", () => {
    if (key === PREFERENCES) openPreferences();
    else open(key);
    if (side && split()) move(key, side === "left" ? 0 : 1);
    // Alone it has the only side there is.
    else if (side && panes()[0].tabs.length > 1) moveToSide(key, side);
    if (line && isThere()) openAt(key, line);
  }, isThere);
}

function drawing(path: string) {
  if (!isDrawing(kindOf(there(path)))) throw new Wrong("no-scene", `${path} is not a scene or a clip.`, "See: strobe files --kind scene");
  show(path);
}

/** The scene that can be seen now. */
function inView() {
  const s = scene();
  if (!s || !stageOn()) throw new Wrong("no-scene", "No scene is in view in the window.", "strobe window open <path> shows one.");
  return s;
}

function toFrame(frame: number) {
  const s = inView();
  if (frame > s.length) throw new Wrong("no-frame", `There is no frame ${frame}. The scene has ${s.length}.`);
  command({ do: "set_frame", frame });
}

/** Runs one editing command on the scene in view. */
function command(c: { do: string; [key: string]: unknown }) {
  if (c.do === "pointer") throw new Wrong("wrong-value", "pointer is what a hand does. select and place do the same with numbers.");
  if (c.do === "undo" || c.do === "redo") {
    const s = inView();
    if (!(c.do === "undo" ? s.canUndo : s.canRedo)) throw new Wrong("not-possible", `${c.do === "undo" ? "Undo" : "Redo"} is not possible now.`);
  }
  if (c.do === "set_frame" && (c.frame as number) > inView().length) throw new Wrong("no-frame", `There is no frame ${c.frame}. The scene has ${inView().length}.`);
  const before = selection();
  quietly("failed", () => run(c), () => !scene()?.error);
  if (c.do !== "select") return;
  const missing = (c.ids as string[]).filter((id) => !selection().includes(id));
  if (!missing.length) return;
  run({ do: "select", ids: before });
  const s = inView();
  throw new Wrong("unknown-shape", `There is no shape called "${missing[0]}" on frame ${s.frame} of the layer ${s.layers.find((l) => l.id === s.layer)?.name ?? s.layer}.`, `See: strobe look ${s.path} --frame ${s.frame}. Another layer: strobe window edit '{"do":"set_layer","layer":"<its id>"}'`);
}

function edit(commands: Ask["commands"]) {
  inView();
  commands!.forEach((c, i) => {
    try {
      command(c);
    } catch (e) {
      const w = e instanceof Wrong ? e : new Wrong("failed", words(e));
      throw new Wrong(w.code, `Command ${i + 1}: ${w.message}${i ? ` The ${i === 1 ? "one" : i} before it ${i === 1 ? "is" : "are"} done.` : ""}`, w.hint);
    }
  });
}

function layout(ask: Ask) {
  if (!project()) throw new Wrong("no-project", "No project is open in the window.", "strobe window project <folder> opens one.");
  if (ask.name !== undefined) {
    if (!layouts().some((l) => l.name === ask.name)) throw new Wrong("unknown-layout", `There is no layout called ${ask.name}.`, `There are ${list(layouts().map((l) => l.name))}.`);
    return pickLayout(ask.name);
  }
  const { panel, width, show: shows, share, split: sides, footer } = ask;
  const said = Object.fromEntries(Object.entries({ panel, width: width === undefined ? undefined : fitPanel(width), show: shows, share, split: sides, footer }).filter(([, v]) => v !== undefined));
  showLayout({ ...layoutNow(), ...said });
}

/** Runs an entry of the menus. What it says is told, too. */
function runEntry(id: string): string | null {
  // What starts a program of the person's is for the person alone, and so is saying which.
  if (id === "open-agent" || id.startsWith("agent.")) throw new Wrong("not-possible", id === "open-agent" ? "Only the person can open their agent." : `Only the person sets ${id}, in Preferences.`, "An agent that wants another one can start it itself.");
  const c = everyCommand().find((x) => x.id === id);
  if (!c) throw new Wrong("unknown-command", `There is no entry "${id}" in the menus.`, "strobe commands lists them.");
  if (c.off?.()) throw new Wrong("not-possible", `${calledOf(c)} is not possible now.`);
  if (id === "quit") {
    if (job()?.busy) throw new Wrong("not-possible", "An export is still running.");
    if (!settled()) throw new Wrong("not-saved", `${unsaved()[0]} changed here and on disk. The person has to choose which version to keep.`);
    // After the answer: nobody would give it otherwise.
    setTimeout(quit, 200);
    return "Strobe closes now.";
  }
  c.run();
  // What asks for a name or a place waits for the person now.
  return c.outside.startsWith("tool:") ? `This waits for the person now. Without the window: strobe ${c.outside.slice(5)}` : null;
}

async function picture(ask: Ask) {
  const out = ask.out!;
  // What was just changed has to be drawn first.
  if (ask.of === "window") return (await later(250), await Studio.windowPicture(out));
  const s = inView();
  await Studio.stagePicture(out, playing() ? playFrame() : s.frame);
}

/** What works on the open project, and so not for somebody who means another one. */
function isOfProject(ask: Ask) {
  if (["state", "project", "layout", "save", "look"].includes(ask.do)) return false;
  if (ask.do === "open" || ask.do === "close") return !ask.path || isFile(pathOf(ask.path));
  return !(ask.do === "picture" && ask.of === "window");
}

async function doIt(ask: Ask): Promise<object> {
  if (ask.in && project() && ask.in !== project()!.root && isOfProject(ask)) {
    throw new Wrong("other-project", `The window has another project open: ${project()!.root}.`, `strobe window project ${ask.in} opens yours.`);
  }
  let says: string | null = null;
  if (["open", "close", "project", "frame", "select", "edit", "play", "run"].includes(ask.do)) await handsOff();
  switch (ask.do) {
    case "state": break;
    case "open": show(ask.path!, ask.line, ask.side); break;
    case "close": {
      const key = ask.path ? pathOf(ask.path) : inFront();
      if (!key || !panes().some((p) => p.tabs.includes(key))) throw new Wrong("no-file", key ? `${ask.path} is not open.` : "No file is open.");
      quietly("not-saved", () => close(key), (closed) => closed);
      break;
    }
    case "project": {
      if (!settled()) throw new Wrong("not-saved", `${unsaved()[0]} changed here and on disk. The person has to choose which version to keep first.`);
      const before = message();
      await openProject(ask.folder!);
      if (project()?.root !== ask.folder) {
        const text = message()?.text ?? "It could not be opened.";
        message.set(before);
        throw new Wrong("no-project", text, "It needs a project's own folder.");
      }
      break;
    }
    case "frame":
      if (ask.path) drawing(ask.path);
      toFrame(ask.frame!);
      break;
    case "select": inView(); command({ do: "select", ids: ask.ids ?? [] }); break;
    case "edit": edit(ask.commands); break;
    case "play":
      if (ask.path) drawing(ask.path);
      inView();
      if (!playing()) quietly("failed", playTimeline, playing);
      break;
    case "stop":
      if (playing()) stop();
      else if (game().on) close(PLAY);
      else says = "Nothing plays.";
      break;
    case "layout": layout(ask); break;
    case "run": says = runEntry(ask.id!); break;
    case "picture": await picture(ask); break;
    // Around a command that writes files of the project: see beside in tools.rs.
    case "save": await handsOff(800); saveAll(); break;
    case "look": lookAtOwn(); lookOutside(); lookAtMaps(); break;
    default: throw new Wrong("no-way", `The window cannot ${ask.do}.`, "It may be an older Strobe than the command.");
  }
  return { ...(says ? { says } : {}), ...(ask.out ? { out: ask.out } : {}), state: state() };
}

/** Takes what is asked, one after the other, as long as the window is open. */
export async function answerAgents() {
  for (;;) {
    const ask = JSON.parse(await Studio.asked()) as Ask;
    let answer: object;
    try {
      answer = await doIt(ask);
    } catch (e) {
      answer = { error: e instanceof Wrong ? e.code : "failed", message: words(e), hint: e instanceof Wrong ? e.hint : null };
    }
    Studio.answer(ask.ask, JSON.stringify(answer));
  }
}
export const closeDoor = () => Studio.closeDoor();

export type Connect = { found: "path" | "beside" | "no"; /** The command as it stands in the lines. */ program: string; agents: { name: string; title: string; command: string; file: string; lines: string; then: string | null }[] };
/** The lines that connect each agent. */
export const connect = () => JSON.parse(Studio.connect()) as Connect;

/** How the skill about Strobe stands with an agent. reads: the folder of another agent whose skill it reads. */
export type Skill = { name: string; title: string; here: boolean; state: "missing" | "installed" | "older" | "changed" | "link"; path: string; reads: string | null };
/** All agents we know, also those that are not on this computer. */
export const skills = () => JSON.parse(Studio.skills()) as Skill[];
/** What strobe doctor says, seen from this window. It takes 5 seconds at most. */
export const doctor = () => Studio.doctor();
/** Puts it in for all that are here, or only for this one, over what somebody changed. */
export const installSkill = (over?: string) => Studio.installSkill(over ?? null);
