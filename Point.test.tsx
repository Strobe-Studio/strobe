// Copy for AI, and Open my agent. Run with bin/test, which says where the strobe program is and gives each start of the app a
// state folder of its own. src/try-door.tsx starts programs and reads and writes files. No real terminal opens here.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const SCENE = "scenes/pointed.scene.yaml";
const DOC = "docs/pointed.md";
const CODE = "docs/pointed.txt";
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);

/** Two layers. On Sky is one shape with a name and one without, on Ball are 17 and a drawing on each of a few frames. */
const scene = `strobe: 1
name: Pointed
size: [1280, 720]
fps: 24
length: 40
layers:
  - id: layer-1
    name: Ball
    keys:
      - at: 1
        shapes:
${Array.from({ length: 17 }, (_, i) => `          - {id: b${i + 1}, kind: rect, x: ${i * 40}, y: 600, w: 20, h: 20, fill: "#ef4444"}`).join("\n")}
      - at: 12
        shapes:
          - {id: b1, kind: rect, x: 0, y: 600, w: 20, h: 20, fill: "#ef4444"}
  - id: layer-2
    name: Sky
    keys:
      - at: 1
        shapes:
          - {id: shape-4, name: sun, kind: rect, x: 540, y: 260, w: 200, h: 200, fill: "#facc15"}
          - {id: cloud, kind: rect, x: 100, y: 100, w: 200, h: 100, fill: "#ffffff"}
`;
const long = "word ".repeat(60).trim();
const doc = `# Pointed\n\nIt hits\nthe ground\nand stays.\n\n${long}\n`;

let tries = 0;
async function tried<T = Record<string, string>>(app: App, what: object): Promise<T> {
  const id = ++tries;
  await app.host.send("try", { id, ...what });
  const key = `tried-${id}`;
  await app.waitUntil(() => app.storage()[key] !== undefined, { timeout: 20000 });
  const said = JSON.parse(app.storage()[key]);
  if (said?.failed) throw new Error(said.failed);
  return said;
}
type Said = { code: number; out: string; err: string };
const run = (app: App, ...args: string[]) => tried<Said>(app, { run: args });
async function says(app: App, ...args: string[]) {
  const r = await run(app, ...args);
  if (r.code !== 0 || r.err) throw new Error(`${args.join(" ")}: ${r.err || r.out}`);
  return r.out;
}
const state = async (app: App) => JSON.parse(await says(app, "window", "--json")).state as { project: { folder: string }; pointed: string | null; front: string };

async function start(more: Parameters<typeof open>[1] = large) {
  const app = await open("./src/try-door.tsx", more);
  await app.waitFor("role:tab[game-design.md]");
  for (let i = 0; i < 60 && !(await tried(app, { files: true }))["home/.local/state/strobe/open.yaml"]; i++) await app.wait(50);
  return app;
}
/** What Copy for AI copies, without the project's path. What strobe window says is the same. */
async function copied(app: App, by: () => Promise<void> = () => app.keyboard.press("mod+shift+c")) {
  const before = app.clipboard();
  await by();
  await app.waitFor("text:Copied for AI");
  if (app.clipboard() === before) await app.wait(200);
  const text = app.clipboard()!;
  const now = await state(app);
  expect(now.pointed).toBe(text);
  expect(text.startsWith(now.project.folder)).toBe(true);
  expect(text.includes("\n")).toBe(false);
  return text.slice(now.project.folder.length);
}
/** Opens the menu of a right click and copies from it. */
const byMenu = (app: App, what: string) => async () => {
  await app.rightClick(what);
  await app.press("text:Copy for AI");
  await app.waitUntil(() => app.count("text:Copy for AI") === 0);
};
test("shapes and frames", async () => {
  const app = await start();
  await tried(app, { put: SCENE, text: scene });
  await says(app, "window", "open", SCENE);
  await app.waitFor("id:stage");
  await app.wait(300);
  // Nothing is selected: the file and its frame.
  expect(await copied(app)).toBe(`: ${SCENE}, frame 1`);
  await says(app, "window", "frame", "13");
  expect(await copied(app)).toBe(`: ${SCENE}, frame 13`);

  // A press on the middle of the stage, where the sun is. (The stage hears the mouse itself, so press does not find it.)
  await app.drag("id:stage", { x: 0, y: 0 });
  await app.waitFor("1 shape selected");
  const one = await copied(app);
  expect(one).toBe(`: ${SCENE}, frame 13, layer Sky: "sun" (shape-4)`);
  await shot(app, "point-shape");
  // What it says leads to the shape.
  const [, path, frame, id] = /^: (.+), frame (\d+), layer .+ \((.+)\)$/.exec(one)!;
  const seen = await says(app, "look", path, "--frame", frame, "--json", "--project", (await state(app)).project.folder);
  expect(seen).toContain(`"${id}"`);
  // The words go after two seconds.
  await app.wait(2300);
  expect(app.count("text:Copied for AI")).toBe(0);

  await says(app, "window", "select", "shape-4", "cloud");
  await app.waitFor("2 shapes selected");
  expect(await copied(app)).toBe(`: ${SCENE}, frame 13, layer Sky: "sun" (shape-4), cloud`);

  // A right press takes what is under it.
  await says(app, "window", "select", "cloud");
  await app.rightClick("id:stage");
  await app.waitFor("text:Copy for AI");
  await app.wait(200);
  await shot(app, "point-menu");
  expect(await copied(app, () => app.press("text:Copy for AI"))).toBe(one);

  await says(app, "window", "frame", "1");
  await says(app, "window", "edit", '{"do":"set_layer","layer":"layer-1"}');
  await says(app, "window", "select", ...Array.from({ length: 17 }, (_, i) => `b${i + 1}`));
  expect(await copied(app)).toBe(`: ${SCENE}, frame 1, layer Ball: b1, b2, b3, b4, b5 and 12 more`);

  // From the frame in front to the one under a press with Shift: the middle of the layer, which is frame 22, and then the
  // middle of what is chosen, which is shorter. (Frames hear the mouse themselves too.)
  await says(app, "window", "frame", "12");
  await app.keyboard.down("shift");
  await app.drag("label:Frames of Ball", { x: 0, y: 0 });
  expect(await copied(app)).toBe(`: ${SCENE}, frames 12 to 22, layer Ball`);
  await shot(app, "point-frames");
  await app.drag("id:stretch", { x: 0, y: 0 });
  expect(await copied(app)).toBe(`: ${SCENE}, frames 12 to 17, layer Ball`);
  // And back from where it began.
  await app.keyboard.up("shift");
  await says(app, "window", "frame", "30");
  await app.keyboard.down("shift");
  await app.drag("label:Frames of Ball", { x: 0, y: 0 });
  await app.keyboard.up("shift");
  expect(await copied(app)).toBe(`: ${SCENE}, frames 22 to 30, layer Ball`);
  // Another frame ends it, and it does not come back.
  await says(app, "window", "frame", "20");
  expect(await copied(app)).toBe(`: ${SCENE}, frame 20, layer Ball: b1`);
  await says(app, "window", "frame", "10");
  expect(await copied(app)).toBe(`: ${SCENE}, frame 10, layer Ball: b1`);
  // A right press on the timeline means the frame under it.
  await app.rightClick("label:Frames of Sky");
  await app.press("text:Copy for AI");
  await app.waitFor("text:Copied for AI");
  expect(app.clipboard()!).toMatch(/pointed\.scene\.yaml, frame \d+, layer Sky$/);
}, 120000);

test("words, files and problems", async () => {
  const app = await start();
  await tried(app, { put: DOC, text: doc });
  await tried(app, { put: CODE, text: "one\ntwo two\nthree\n" });
  await says(app, "window", "open", DOC);
  await app.wait(300);
  expect(await copied(app)).toBe(`: ${DOC}`);
  // The cursor to the start, two lines down, and then with Shift.
  await app.type("label:Document text", "");
  await app.keyboard.press("mod+home");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("shift+down");
  await app.keyboard.press("shift+down");
  await app.keyboard.press("shift+end");
  await app.wait(150);
  expect(await copied(app)).toBe(`: ${DOC}, lines 3 to 5: "It hits the ground and stays."`);
  await shot(app, "point-words");
  expect(await copied(app, byMenu(app, "label:Document text"))).toBe(`: ${DOC}, lines 3 to 5: "It hits the ground and stays."`);
  // Whole lines end with the last of them, and long ones are cut.
  await app.keyboard.press("mod+end");
  await app.keyboard.press("up");
  await app.keyboard.press("home");
  await app.keyboard.press("home");
  await app.keyboard.press("shift+mod+end");
  await app.wait(150);
  const cut = await copied(app);
  expect(cut).toMatch(/^: docs\/pointed\.md, line 7: "word word .*…"$/);
  expect(/"(.*)…"$/.exec(cut)![1].length).toBeLessThan(201);

  await says(app, "window", "open", CODE);
  await app.wait(300);
  await app.type("label:File text", "");
  await app.keyboard.press("mod+home");
  await app.keyboard.press("down");
  await app.keyboard.press("shift+end");
  await app.wait(150);
  expect(await copied(app)).toBe(`: ${CODE}, line 2: "two two"`);
  expect(await copied(app, byMenu(app, "label:File text"))).toBe(`: ${CODE}, line 2: "two two"`);

  // Files: with the arrow keys, with Ctrl, a clip, and the menu of one that is not chosen.
  await app.press("label:Files >> text:ball.md");
  await app.wait(200);
  await app.keyboard.press("down");
  await app.wait(150);
  expect(await copied(app)).toBe(": docs/game-design.md");
  await app.press("label:Files >> text:ball.md");
  await app.keyboard.down("ctrl");
  await app.press("label:Files >> text:art-style.md");
  await app.press("label:Files >> text:Hero");
  await app.keyboard.up("ctrl");
  await app.wait(150);
  expect(await copied(app)).toBe(": docs/ball.md, docs/art-style.md, library/Hero.clip.yaml");
  expect((await state(app)).front).toBe("docs/ball.md");
  await shot(app, "point-files");
  expect(await copied(app, byMenu(app, "label:Files >> text:art-style.md"))).toBe(": docs/ball.md, docs/art-style.md, library/Hero.clip.yaml");
  expect(await copied(app, byMenu(app, "label:Files >> text:Coin"))).toBe(": library/Coin.clip.yaml");

  // A problem that is pressed, and from its menu.
  await tried(app, { put: "docs/pointed-bad.md", text: "# Bad\n\n[[nowhere]]\n" });
  await app.press("id:problems");
  await app.waitFor("text:docs/pointed-bad.md:3", { timeout: 15000 });
  expect(await copied(app, byMenu(app, "text:docs/pointed-bad.md:3"))).toMatch(/^: docs\/pointed-bad\.md, line 3: \[\[nowhere\]\] leads nowhere/);
  await app.press("text:docs/pointed-bad.md:3");
  await app.wait(300);
  expect(await copied(app)).toMatch(/^: docs\/pointed-bad\.md, line 3/);
  await tried(app, { remove: ["docs/pointed-bad.md", DOC, CODE], in: (await state(app)).project.folder });
}, 120000);

test("a mistake in the Play tab", async () => {
  const app = await start();
  await tried(app, { put: SCENE, text: scene });
  const root = (await state(app)).project.folder;
  await tried(app, { put: "scenes/pointed.ts", text: 'import { Scene } from "strobe";\n\nexport default class Pointed extends Scene {\n  start() {\n    throw new Error("The ball is lost");\n  }\n}\n' });
  await says(app, "window", "open", SCENE);
  await says(app, "window", "run", "game");
  await app.waitFor("role:button[Go on]", { timeout: 15000 });
  await app.wait(200);
  expect(await copied(app)).toMatch(/^: scenes\/pointed\.ts, line 5: .*The ball is lost/);
  await tried(app, { put: "scenes/pointed.ts", text: "export const = 1;\n" });
  await says(app, "window", "stop");
  await says(app, "window", "run", "game");
  await app.waitFor("The game cannot start yet.", { timeout: 15000 });
  expect(await copied(app)).toMatch(/^: scenes\/pointed\.ts, line 1: ./);
  await says(app, "window", "stop");
  await says(app, "window", "close", SCENE);
  await tried(app, { remove: [SCENE, "scenes/pointed.ts"], in: root });
}, 90000);

const ASK = "Which command starts your agent? For example: claude, codex, opencode, hermes.";
/** A terminal that is none: it writes down its folder and its words, and that it is still there after a while. */
const NOTE = 'd=$(dirname "$0")\nprintf "%s\\n" "$PWD" "$@" > "$d/words.new"\nmv "$d/words.new" "$d/words.yaml"\nsleep 4\necho yes > "$d/after.yaml"\n';
const PREFERENCES = "config/preferences.yaml";
const settings = (folder: string) => `agent:\n  run: my-agent --say 'two "odd" $words'\n  terminal: sh "${folder}/note.sh" {folder} {run}\n`;
const openAgent = async (app: App) => {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", "Open my agent");
  await app.wait(200);
  await app.keyboard.press("enter");
  await app.wait(200);
};

test("Open my agent goes on when Strobe quits", async () => {
  const app = await start();
  const folder = app.storage().state;
  const odd = `${folder}/my "odd" $film`;
  await tried(app, { mine: "note.sh", text: NOTE });
  await tried(app, { mine: PREFERENCES, text: settings(folder) });
  await says(app, "new", odd);
  await says(app, "window", "project", odd);
  await app.wait(1500);
  await openAgent(app);
  for (let i = 0; i < 60 && !(await tried(app, { files: true }))["words.yaml"]; i++) await app.wait(50);
  const files = await tried(app, { files: true });
  expect(files["words.yaml"]).toBe([odd, odd, "my-agent", "--say", 'two "odd" $words', ""].join("\n"));
  expect(files["after.yaml"]).toBe(undefined);
  expect(app.count("role:button[Dismiss]")).toBe(0);
  const storage = app.storage();
  await says(app, "window", "run", "quit");
  // The window is gone when it takes no more steps.
  let gone = false;
  for (let i = 0; i < 40 && !gone; i++) gone = await app.wait(100).then(() => false, () => true);
  expect(gone).toBe(true);
  const again = await open("./src/try-door.tsx", { ...large, storage });
  let after = "";
  for (let i = 0; i < 100 && !after; i++) (await again.wait(100), (after = (await tried(again, { files: true }))["after.yaml"] ?? ""));
  expect(after).toBe("yes\n");
}, 90000);

test("Open my agent with nothing set, without the program, and through the door", async () => {
  const app = await start();
  const field = `label:${ASK}`;
  await openAgent(app);
  await app.waitFor(field);
  await app.wait(400);
  // The field has the cursor.
  await app.keyboard.press("x");
  await app.wait(150);
  expect(app.value(field)).toBe("x");
  await app.clear(field);
  await shot(app, "agent-preferences");
  await app.type(field, "claude");
  await app.keyboard.press("enter");
  await app.wait(300);
  expect((await tried(app, { files: true }))[PREFERENCES]).toBe("agent:\n  run: claude\n");

  await tried(app, { mine: PREFERENCES, text: "agent:\n  run: claude\n  terminal: strobe-no-such-terminal {run}\n" });
  await app.wait(2500);
  await openAgent(app);
  await app.waitFor("text:No terminal was found. Set agent.terminal in Preferences, such as: foot -D {folder} {run}");
  await app.press("role:button[Dismiss]");

  for (const [id, words] of [["open-agent", "Only the person can open their agent."], ["agent.run", "Only the person sets agent.run"], ["agent.terminal", "Only the person sets agent.terminal"]]) {
    const r = await run(app, "window", "run", id);
    expect([r.code === 0, r.out]).toEqual([false, ""]);
    expect(r.err).toContain(words);
  }
  expect((await tried(app, { files: true }))[PREFERENCES]).toContain("strobe-no-such-terminal");

  // A project never says what to run.
  const root = (await state(app)).project.folder;
  const { text } = await tried(app, { read: "strobe.yaml" });
  await tried(app, { put: "strobe.yaml", text: `${text.trimEnd()}\nagent: { run: other }\n` });
  const check = await run(app, "check", root);
  await tried(app, { put: "strobe.yaml", text });
  expect(check.out + check.err).toContain("agent.run does nothing here. It is each person's own, and belongs in preferences.yaml.");
}, 90000);

test("the menus and Preferences at a small size", async () => {
  const app = await start(small);
  await app.press("role:button[Menu]");
  await app.waitFor("text:Open my agent");
  await app.wait(300);
  await shot(app, "agent-menu-small");
  await app.keyboard.press("escape");
  await openAgent(app);
  await app.waitFor(`label:${ASK}`);
  await app.wait(400);
  await shot(app, "agent-preferences-small");
}, 60000);

test("the plate", async () => {
  const first = await start();
  const folder = first.storage().state;
  await tried(first, { mine: "note.sh", text: NOTE });
  const app = await open("./src/try-hand-over.tsx", { width: 620, height: 240, storage: { state: folder, settings: settings(folder) } });
  await app.waitUntil(() => app.storage().ready === "yes", { timeout: 15000 });
  await shot(app, "hand-over");
  expect(app.count("text:Paste it into your agent.")).toBe(0);
  await app.press("role:button[Copy this for your agent]");
  await app.waitFor("text:Paste it into your agent.");
  expect(app.clipboard()).toBe("In /home/me/my-film, run `strobe job boards/story.board.yaml next` and do what it says. Go on until it says that it waits or is done.");
  await shot(app, "hand-over-copied");
  await app.press("role:button[Open my agent]");
  for (let i = 0; i < 60 && !(await tried(first, { files: true }))["words.yaml"]; i++) await first.wait(50);
  expect((await tried(first, { files: true }))["words.yaml"]).toContain('my-agent\n--say\ntwo "odd" $words\n');
}, 60000);
