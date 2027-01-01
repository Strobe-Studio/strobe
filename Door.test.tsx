// The window as agents use it: the real strobe program asks it. Run with bin/test, which says where the program is and gives
// each start of the app a home folder of its own. src/try-door.tsx starts the programs and says what came of it.
import { type App, expect, open, test } from "nsh/test";
import commands from "./crates/strobe-core/src/window.json";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);
const SCENE = "scenes/first-bounce.scene.yaml";
const HILL = "levels/hill.map.yaml";
const CLOSED = "Strobe is not open. Everything but window works without it.\n";
const FILE = "home/.local/state/strobe/open.yaml";
const ENTRIES = commands as { id: string; label: string; outside: string }[];
const MAPS = ["copy-map", "cut-map", "paste-map"];
/** Opens a map and puts an area in selection and a stamp in hand, so the map's clipboard commands are possible. */
async function mapClipboard(app: App) {
  await says(app, "open", HILL);
  await app.waitFor("id:map");
  await tried(app, { mapeditopen: HILL });
  await tried(app, { mapedit: HILL, command: { do: "tool", tool: "select" } });
  await tried(app, { mapedit: HILL, command: { do: "pointer", phase: "down", x: 320, y: 240, w: 640, h: 480 } });
  await tried(app, { mapedit: HILL, command: { do: "pointer", phase: "up", x: 320, y: 240, w: 640, h: 480 } });
  await tried(app, { mapedit: HILL, command: { do: "copy" } });
}

async function start(size = large) {
  const app = await open("./src/try-door.tsx", size);
  await app.waitFor("role:tab[game-design.md]");
  // The file comes from a thread of its own.
  for (let i = 0; i < 50 && !(await tried(app, { files: true }))[FILE]; i++) await app.wait(50);
  return app;
}
let tries = 0;
/** Has src/try-door.tsx try something, and waits for what came of it. */
const tried = async <T = Record<string, string>>(app: App, what: object) => (await trying<T>(app, what))();
/** The same in two steps, for what goes on meanwhile: waiting for it would hold up the other steps of the test. */
async function trying<T>(app: App, what: object): Promise<() => Promise<T>> {
  const id = ++tries;
  await app.host.send("try", { id, ...what });
  return async () => {
    const key = `tried-${id}`;
    await app.waitUntil(() => app.storage()[key] !== undefined, { timeout: 20000 });
    const said = JSON.parse(app.storage()[key]);
    if (said?.failed) throw new Error(said.failed);
    return said;
  };
}
type Said = { code: number; out: string; err: string };
const run = (app: App, ...args: string[]) => tried<Said>(app, { run: args });
/** What strobe window prints. */
async function says(app: App, ...args: string[]) {
  const r = await run(app, "window", ...args);
  if (r.code !== 0 || r.err) throw new Error(`${args.join(" ")}: ${r.err || r.out}`);
  return r.out;
}
async function refused(app: App, ...args: string[]) {
  const r = await run(app, "window", ...args);
  expect([r.code === 0, r.out]).toEqual([false, ""]);
  return r.err;
}
type State = {
  project: { folder: string } | null; front: string | null; side: string | null; sides: { tabs: string[]; front: string | null }[]; playing: string | null; unsaved: string[]; message: string | null;
  scene: { path: string; frame: number; length: number; layer: string; selected: string[] } | null; layout: Record<string, unknown>;
};
const state = async (app: App) => JSON.parse(await says(app, "--json")).state as State;
const all = (app: App) => app.texts().join("\n");
const text = async (app: App, path: string) => (await tried(app, { read: path })).text;
/** What waits for the person: a name, a place, a choice. */
const dialogs = (app: App) => app.count("role:dialog") + app.count("role:alertdialog");

test("every way of strobe window", async () => {
  const app = await start();
  const root = (await tried(app, { read: "strobe.yaml" })).root;
  expect(await says(app)).toContain(`First bounce, in ${root}\nIn front: docs/game-design.md.\n`);

  expect(await says(app, "open", SCENE)).toBe(`In front: ${SCENE}, frame 1 of 48, layer layer-3.\n`);
  await app.waitFor("id:stage");
  expect(await says(app, "frame", "13")).toContain("frame 13 of 48");
  expect(all(app)).toContain("Frame 13 of 48");
  expect(await refused(app, "frame", "49")).toContain("There is no frame 49. The scene has 48.");
  expect(await says(app, "select", "ball")).toContain("selected: ball");
  await app.waitFor("1 shape selected");
  expect(await refused(app, "select", "bal")).toContain('There is no shape called "bal"');
  expect((await state(app)).scene).toEqual({ path: SCENE, frame: 13, length: 48, layer: "layer-3", selected: ["ball"] });
  // The window's own picture, and the stage without what stands around it.
  expect(await says(app, "picture", "--of", "window", "--out", `${root}/../door-window.png`)).toContain("The picture is ");
  await says(app, "picture", "--out", `${root}/../door-stage.png`);
  for (const [name, width, height] of [["window", 1500, 920], ["stage", 1280, 720]] as const) {
    const png = await tried<{ width: number; height: number; colours: number }>(app, { png: `${root}/../door-${name}.png` });
    expect([png.width, png.height]).toEqual([width, height]);
    expect(png.colours).toBeGreaterThan(name === "window" ? 50 : 3);
  }
  await shot(app, "door-selected");

  // Each one is a step to undo.
  await says(app, "edit", '{"do":"place","h":40}', '{"do":"set_background","color":"#dbeafe"}');
  await says(app, "edit", '{"do":"undo"}');
  await app.wait(800);
  expect(await text(app, SCENE)).toContain("#fde7c3");
  expect(await refused(app, "edit", '{"do":"set_frame","frame":2}', '{"do":"set_frame","frame":99}')).toContain("Command 2: There is no frame 99. The scene has 48. The one before it is done.");
  await says(app, "edit", '{"do":"set_frame","frame":13}', '{"do":"undo"}');
  expect(await refused(app, "run", "undo")).toBe("Undo is not possible now.\n");

  expect(await says(app, "play")).toContain("The timeline plays");
  await app.waitFor("role:button[Stop the scene (Space)]");
  expect((await state(app)).playing).toBe("timeline");
  expect(await says(app, "stop")).not.toContain("plays");
  expect(await says(app, "stop")).toContain("Nothing plays.");
  await says(app, "run", "game");
  expect((await state(app)).front).toBe("strobe:play");
  await says(app, "stop");

  await says(app, "open", "docs/ball.md", "--side", "right", "--line", "3");
  const two = await state(app);
  expect([two.sides.length, two.sides[1].front, two.side]).toEqual([2, "docs/ball.md", "right"]);
  await shot(app, "door-two-sides");
  await says(app, "layout", "--panel", "left", "--width", "300", "--show", "both", "--split", "0.4");
  const { panel, width, show, split } = (await state(app)).layout;
  expect([panel, width, show, split]).toEqual(["left", 300, "both", 0.4]);
  await app.wait(300);
  await shot(app, "door-layout");
  expect(await refused(app, "layout", "Nowhere")).toContain("There is no layout called Nowhere.");
  await says(app, "layout", "--panel", "right", "--split", "none");
  await says(app, "close", "docs/ball.md");
  expect(app.count("role:tab[ball.md]")).toBe(0);
  expect(await refused(app, "close", "docs/ball.md")).toContain("is not open");
  expect(await refused(app, "open", "docs/none.md")).toContain("There is no docs/none.md in the project. See: strobe files");
  expect(await says(app, "open", "strobe:preferences")).toBe("In front: strobe:preferences.\n");
  await app.waitFor("id:find-setting");

  // Somebody who stands in another project does not steer this one by accident.
  await run(app, "new", `${root}-other`);
  const other = await tried<Said>(app, { run: ["window", "frame", "3"], from: `${root}-other` });
  expect(other.err).toContain(`The window has another project open: ${root}. strobe window project ${root}-other opens yours.`);
  await says(app, "project", `${root}-other`);
  expect((await state(app)).project!.folder).toBe(`${root}-other`);
  expect((await tried<Said>(app, { run: ["window", "open", "scenes/scene-1.scene.yaml"], from: `${root}-other` })).err).toBe("");
  await says(app, "project", root);
  expect((await state(app)).project!.folder).toBe(root);
  expect(dialogs(app)).toBe(0);
}, 120000);

test("every entry that is about the window alone runs by its id, and asks for nothing", async () => {
  const app = await start();
  // save-stamp asks for a name, so it waits for the person like new-doc does, and is tried at the end.
  for (const c of ENTRIES.filter((e) => e.outside === "window" && !["quit", "open-agent", "save-stamp"].includes(e.id))) {
    // So that each of them is possible.
    await says(app, "open", "docs/ball.md");
    if (c.id === "reopen") await says(app, "close", "docs/ball.md");
    else if (MAPS.includes(c.id)) await mapClipboard(app);
    else if (["closer", "further", "fit", "actual"].includes(c.id)) await says(app, "open", "library/pictures/ball.png");
    else if (!["close", "next", "previous"].includes(c.id)) await says(app, "open", SCENE);
    await says(app, "run", c.id);
    await app.wait(60);
    expect([c.id, dialogs(app), app.count("id:new-name"), app.count("label:Find")]).toEqual([c.id, 0, 0, 0]);
    if (["panel", "focus", "split", "console"].includes(c.id)) await says(app, "run", c.id);
    if (["game", "play"].includes(c.id)) await says(app, "stop");
  }
  // What does wait for a person says what to take in its place.
  expect(await says(app, "run", "new-doc")).toContain("This waits for the person now. Without the window: strobe add");
  await app.waitFor("id:new-name");
  expect(dialogs(app)).toBe(1);
  await app.keyboard.press("escape");
  // Save as stamp waits for a name too, with a stamp in hand from a map.
  await mapClipboard(app);
  await says(app, "run", "save-stamp");
  await app.waitFor("id:new-name");
  expect(dialogs(app)).toBe(1);
  await app.keyboard.press("escape");
  expect(await refused(app, "run", "splitt")).toContain('There is no entry "splitt" in the menus.');
}, 120000);

test("typing and dragging go on while agents ask", async () => {
  const app = await start();
  await says(app, "open", "docs/ball.md");
  // This puts the cursor there.
  await app.type("label:Document text", "Here: ");
  /** Types it letter by letter. The answer is how long each took, the slowest last. */
  const typed = async (words: string) => {
    const took: number[] = [];
    for (const letter of words) {
      const began = Date.now();
      await app.keyboard.press(letter === " " ? "space" : letter);
      took.push(Date.now() - began);
    }
    return took.sort((a, b) => a - b);
  };
  const words = ["this is how fast it is when nobody asks and ", "nothing of this gets lost while others ask "];
  const quiet = await typed(words[0]);
  // As fast as they can, and others all the time while the letters come.
  const burst = await trying<{ right: number; ms: number }>(app, { times: 200, after: 1500, ask: { do: "state" } });
  const asking = await trying<{ right: number; ms: number }>(app, { times: 200, pause: 20, after: 1000, ask: { do: "state" } });
  const asked = await typed(words[1]);
  const [inARow, between] = [await burst(), await asking()];
  expect([inARow.right, between.right]).toEqual([200, 200]);
  const [middle, slowest] = [(t: number[]) => t[t.length >> 1], (t: number[]) => t.at(-1)!];
  console.log(`A letter took ${middle(quiet)} ms, ${slowest(quiet)} at most. While agents asked: ${middle(asked)} ms, ${slowest(asked)} at most. 200 calls in a row took ${inARow.ms} ms, those between the letters ${between.ms} ms.`);
  expect(middle(asked)).toBeLessThan(middle(quiet) + 30);
  expect(slowest(asked)).toBeLessThan(slowest(quiet) + 100);
  await app.wait(900);
  expect(await text(app, "docs/ball.md")).toContain(`Here: ${words.join("")}`);

  await says(app, "open", SCENE);
  await app.press("role:button[Rectangle (R)]");
  const more = await trying<{ right: number }>(app, { times: 100, pause: 10, ask: { do: "state" } });
  await app.dragAndHold("id:stage", { x: 90, y: 70 });
  // Nothing moves under the person's hand.
  expect(await refused(app, "frame", "20")).toContain("The person is dragging something on the stage right now.");
  await app.drop();
  expect((await more()).right).toBe(100);
  await app.waitFor("1 shape selected");
  expect((await state(app)).scene!.frame).toBe(1);
}, 120000);

test("a change by an agent right after one by hand: both are there", async () => {
  const app = await start();
  await says(app, "open", SCENE);
  await says(app, "frame", "24");
  await app.press("role:button[Ellipse (O)]");
  await app.drag("id:stage", { x: 60, y: 60 });
  const mine = (await state(app)).scene!.selected[0];
  const r = await tried<Said>(app, { run: ["change", SCENE, '{"do":"set_background","color":"#dbeafe"}'], from: (await tried(app, { read: SCENE })).root });
  expect([r.code, r.err]).toEqual([0, ""]);
  // At once, and not after the next look of every second.
  const now = await text(app, SCENE);
  expect([now.includes("#dbeafe"), now.includes(`id: ${mine}`)]).toEqual([true, true]);
  await app.wait(1500);
  const after = await state(app);
  expect([after.message, after.unsaved, dialogs(app)]).toEqual([null, [], 0]);
  expect((await text(app, SCENE)).includes(`id: ${mine}`)).toBe(true);
  await shot(app, "door-both");
}, 60000);

test("strangers, half lines, other windows and what a crash left", async () => {
  const app = await start();
  type Heard = { said: string; ms: number };
  const raw = (raw: string, more: object = {}) => tried<Heard>(app, { raw, ...more });
  expect(JSON.parse((await raw('{"token":"$","do":"state"}\n')).said).state.front).toBe("docs/game-design.md");
  // Closed without a word.
  for (const line of ['{"token":"abcdefghijklmnopqrstuvwxyzabcdef","do":"state"}\n', '{"do":"state"}\n', "GET / HTTP/1.1\r\n", "[]\n"]) expect((await raw(line)).said).toBe("");
  expect((await raw('{"token":"$","do":"state","x":"', { more: 1100000 })).said).toBe("");
  const half = await raw('{"token":"$","do":"sta');
  expect([half.said, half.ms > 3000 && half.ms < 8000]).toEqual(["", true]);
  for (let i = 0; i < 5; i++) await raw('{"token":"$","do":"state"}\n', { leave: true });
  expect(await says(app)).toContain("game-design.md");
  // A second window leaves the file to the first.
  expect((await tried<{ kept: boolean }>(app, { second: true })).kept).toBe(true);
  expect(await says(app)).toContain("game-design.md");

  const allowed = (yes: boolean) => tried(app, { mine: "config/preferences.yaml", text: `outside:\n  window: ${yes}\n` });
  await allowed(false);
  for (let i = 0; i < 60 && (await tried(app, { files: true }))[FILE]; i++) await app.wait(50);
  expect((await tried(app, { files: true }))[FILE]).toBe(undefined);
  expect(await refused(app)).toBe(CLOSED);
  // A crash leaves the file, and nobody is behind its port.
  await tried(app, { mine: FILE, text: `port: 1\ntoken: abcdefghijklmnopqrstuvwxyzabcdef\npid: 1\nproject: null\n` });
  expect(await refused(app)).toBe(CLOSED);
  await allowed(true);
  for (let i = 0; i < 80 && (await run(app, "window")).code !== 0; i++) await app.wait(50);
  expect(await says(app)).toContain("game-design.md");
}, 60000);

test("over MCP, from a server that knows only HOME and PATH", async () => {
  const app = await start();
  const call = (id: number, name: string, input: object) => ({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: input } });
  const lines = [
    { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "test", version: "1" } } },
    { jsonrpc: "2.0", method: "notifications/initialized" },
    call(2, "strobe_do", { command: "window", input: { do: "open", path: SCENE } }),
  ];
  const r = await tried<Said>(app, { run: ["mcp"], from: "/", lines });
  expect(r.out).toContain(`In front: ${SCENE}, frame 1 of 48`);
  await app.waitFor("id:stage");
  // Calls may be answered in any order, so what comes after it is a call of its own.
  const again = await tried<Said>(app, { run: ["mcp"], from: "/", lines: [...lines.slice(0, 2), call(2, "strobe_do", { command: "window", input: { do: "frame", frame: 13 } }), call(3, "strobe_project", {})] });
  expect(again.out).toContain("frame 13 of 48");
  expect(again.out).toContain("First bounce, in ");
  await app.waitFor("Frame 13 of 48");
}, 60000);

test("Preferences: tell your agents about Strobe", async () => {
  const app = await start();
  const page = async (of: App) => {
    await of.keyboard.press("mod+,");
    await of.waitFor("id:find-setting");
    await of.press("role:button[Connect an agent]");
    await of.waitFor("Tell your agents about Strobe");
    await of.wait(300);
  };
  await page(app);
  await app.waitFor("No agent was found on this computer.");
  expect(app.count("role:button[Install the skill]")).toBe(0);
  // The page looks again when it opens.
  const CODEX = "home/.agents/skills/strobe/SKILL.md";
  for (const file of ["home/.claude/a", "home/.config/opencode/a", "home/.hermes/a", "home/.codex/a", CODEX]) await tried(app, { mine: file, text: "mine\n" });
  await app.press("role:button[General]");
  await app.press("role:button[Connect an agent]");
  await app.waitFor("Not installed");
  await app.wait(300);
  await shot(app, "skill-before");
  const before = all(app);
  for (const words of ["Claude Code", "Reads the one in ~/.agents", "Changed by hand"]) expect(before).toContain(words);
  expect(app.count("id:skill.pi")).toBe(0);
  await app.press("role:button[Install the skill]");
  await app.waitFor("Installed");
  await app.wait(300);
  await shot(app, "skill-after");
  expect(all(app)).not.toContain("Not installed");
  // The one that was changed stays, and its row says so. Nothing went wrong.
  expect(app.count("role:button[Dismiss]")).toBe(0);
  expect(all(app)).toContain("Changed by hand");
  expect((await run(app, "skill", "list")).out).toContain("claude    up to date: ~/.claude/skills/strobe/SKILL.md\ncodex     changed by hand");
  await app.press("role:button[Write over the skill for Codex]");
  await app.waitUntil(() => !all(app).includes("Changed by hand"));
  expect((await run(app, "skill", "list")).out).toContain(`codex     up to date: ~/${CODEX.slice(5)}`);
  await app.wait(300);
  await shot(app, "skill-all");

  const tight = await start(small);
  for (const file of ["home/.claude/a", "home/.hermes/a"]) await tried(tight, { mine: file, text: "" });
  await page(tight);
  await shot(tight, "skill-small");
}, 60000);

test("Preferences: Connect an agent", async () => {
  const app = await start(small);
  await app.keyboard.press("mod+,");
  await app.waitFor("id:find-setting");
  await app.press("role:button[Connect an agent]");
  await app.waitFor("Any agent that speaks MCP or can run a command can use Strobe.");
  await app.wait(300);
  await shot(app, "connect-small");
  for (const name of ["Claude Code", "Codex", "Hermes"]) expect(all(app)).toContain(name);
  await app.press("role:button[Copy the command for Claude Code]");
  await app.waitUntil(() => app.clipboard()?.startsWith("claude mcp add") === true);
  await app.waitFor("Copied");
  await app.press("role:button[Copy the lines for Codex]");
  await app.waitUntil(() => app.clipboard()?.includes("[mcp_servers.strobe]") === true);
  await app.press("role:button[Copy the command for another agent]");
  await app.waitUntil(() => /strobe"? mcp$/.test(app.clipboard() ?? ""));
  await app.type("id:find-setting", "codex");
  await app.wait(200);
  expect(app.count("id:connect.codex")).toBe(1);

  const wide = await start();
  await wide.keyboard.press("mod+,");
  await wide.waitFor("id:find-setting");
  await wide.press("role:button[Connect an agent]");
  await wide.wait(400);
  await shot(wide, "connect");
}, 60000);
