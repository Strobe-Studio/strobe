// Settings that count while the window is open, what it remembers, and layouts. Run with bin/test, which gives each start of
// the app a state folder of its own; its name is in the app's storage. src/try-settings.tsx writes and reads the files in it.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);

async function start(more: Parameters<typeof open>[1] = large) {
  const app = await open("./src/try-settings.tsx", more);
  await app.waitFor("role:tab[game-design.md]");
  return app;
}
/** Has the app write one of the files in src/try-settings.tsx. */
const write = (app: App, which: number) => app.keyboard.press(`mod+shift+${which}`);
/** The files in the state folder. */
const files = (app: App) => JSON.parse(app.storage().files ?? "{}") as Record<string, string>;
const WINDOW = "window.yaml";
const LAYOUTS = "config/layouts.yaml";
/** Waits until a file says all this. The one about the project has a number in its name. */
async function says(app: App, name: string, ...words: string[]) {
  const text = () => Object.entries(files(app)).find(([path]) => path.startsWith(name))?.[1] ?? "";
  await app.waitUntil(() => words.every((w) => text().includes(w)), { timeout: 5000 });
  return text();
}
/** Runs a command by its name. */
async function find(app: App, name: string) {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", name);
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.waitFor("label:Find", { state: "gone" });
}
/** The frame of a view with a testID, in points of the window. */
function frame(app: App, id: string) {
  type Node = ReturnType<App["layoutTree"]>[number];
  const look = (nodes: Node[]): Node | undefined => nodes.reduce<Node | undefined>((found, n) => found ?? (n.testID === id ? n : look(n.children)), undefined);
  const found = look(app.layoutTree());
  if (!found) throw new Error(`${id} is not there`);
  return found.frame;
}
const rounded = (n: number) => Math.round(n);

test("the settings files count, also while the window is open", async () => {
  const before = await start();
  await says(before, "projects/", "loop: true");
  await write(before, 1);
  // How a project plays is remembered for it, so the setting is only for new ones.
  await write(before, 9);
  await before.wait(200);
  const app = await start({ ...large, storage: before.storage() });
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]");
  // It plays once: the switch offers the loop.
  await app.waitFor("role:button[Play in a loop]");
  expect(app.viewStyle("id:around")?.backgroundColor).toBe("#0f3d2eff");
  await app.wait(400);
  await shot(app, "settings-1");

  await write(app, 2);
  await app.waitUntil(() => app.viewStyle("id:around")?.backgroundColor === "#5b2140ff", { timeout: 2000 });
  await app.wait(400);
  await shot(app, "settings-2");
  expect(app.count("role:button[Play in a loop]")).toBe(1);
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 60000);

test("a mistake is told with its line, and nothing else changes", async () => {
  const app = await start();
  await app.press("role:tab[first-bounce]");
  await write(app, 1);
  const around = () => app.viewStyle("id:around")?.backgroundColor;
  await app.waitUntil(() => around() === "#0f3d2eff", { timeout: 2000 });
  await write(app, 3);
  const all = () => app.texts().join("\n");
  await app.waitUntil(() => all().includes("preferences.yaml:2: "), { timeout: 3000 });
  expect(around()).toBe("#0f3d2eff");
  expect(app.count("role:button[Open]")).toBe(1);
  await shot(app, "settings-mistake");
  // It is told once.
  await app.press("role:button[Dismiss]");
  await app.wait(2300);
  expect(app.count("role:button[Dismiss]")).toBe(0);
  // It stays in the list. Other tests may have left problems of the project there.
  const listed = async () => {
    await app.press("id:problems");
    await app.wait(300);
    const found = all().includes("preferences.yaml, line 2");
    await app.keyboard.press("escape");
    await app.wait(200);
    return found;
  };
  expect(await listed()).toBe(true);
  await write(app, 2);
  await app.waitUntil(() => around() === "#5b2140ff", { timeout: 2000 });
  expect(await listed()).toBe(false);
  // A message that stands goes when the mistake is mended.
  await write(app, 4);
  await app.waitUntil(() => all().includes("preferences.yaml:1: look.text is 99. It takes a number from 10 to 28."), { timeout: 3000 });
  await write(app, 2);
  await app.waitFor("role:button[Dismiss]", { state: "gone", timeout: 4000 });
}, 60000);

test("the panel's width is remembered, and is no setting", async () => {
  const app = await start();
  expect(rounded(frame(app, "panel").width)).toBe(276);
  await app.drag("label:Resize the panel", { x: -84 });
  await app.wait(200);
  expect(rounded(frame(app, "panel").width)).toBe(360);
  await app.press("audio");
  await says(app, WINDOW, "width: 360", "project: ");
  await says(app, "projects/", "audio: closed");
  expect(LAYOUTS in files(app)).toBe(false);
  const again = await start({ ...large, storage: app.storage() });
  await again.waitFor("id:panel");
  await again.wait(300);
  expect(rounded(frame(again, "panel").width)).toBe(360);
  // Not wider than it may be.
  await again.drag("label:Resize the panel", { x: -400 });
  await again.wait(200);
  expect(rounded(frame(again, "panel").width)).toBe(480);
}, 60000);

test("layouts are picked and saved by name", async () => {
  const app = await start();
  await write(app, 5);
  await find(app, "Layout: Code");
  await app.wait(300);
  expect([frame(app, "panel").x, rounded(frame(app, "panel").width)]).toEqual([0, 260]);
  await app.press("role:tab[first-bounce]");
  await app.wait(400);
  await shot(app, "layout-code");
  await app.drag("label:Resize the panel", { x: 40 });
  await app.wait(200);
  expect(rounded(frame(app, "panel").width)).toBe(300);

  await app.press("role:button[Menu]");
  await app.press("role:button[View]");
  await app.wait(300);
  await shot(app, "layout-menu");
  await app.press("text:Save this layout");
  await app.waitFor("id:new-name");
  await app.type("id:new-name", "Night");
  await app.wait(100);
  await shot(app, "layout-save");
  await app.keyboard.press("enter");
  await app.waitFor("id:new-name", { state: "gone" });
  const file = await says(app, LAYOUTS, "footer: true", "panel: left", "width: 300", "# dark");
  expect(file.startsWith("# mine\n")).toBe(true);

  // Directing has two sides, and no tab is closed.
  const tabs = app.count("role:tab");
  await find(app, "Layout: Directing");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.wait(300);
  expect([rounded(frame(app, "panel").x), app.count("role:tab")]).toEqual([1500 - 276, tabs]);
  await shot(app, "layout-directing");
  await find(app, "Layout: Night");
  await app.waitFor("role:tablist[Tabs at the right]", { state: "gone" });
  await app.wait(300);
  expect([frame(app, "panel").x, rounded(frame(app, "panel").width), app.count("role:tab")]).toEqual([0, 300, tabs]);
  expect(app.count("role:button[Dismiss]")).toBe(0);

  // Small, with two sides as well: the tabs stand over their pages.
  const little = await start({ ...small, storage: app.storage() });
  await little.wait(500);
  expect(frame(little, "panel").x).toBe(0);
  await shot(little, "layout-small");
  await little.keyboard.press("mod+\\");
  await little.waitFor("role:tablist[Tabs at the right]");
  await little.wait(300);
  await shot(little, "layout-small-split");
}, 90000);

test("what was kept in the app's own storage is taken over once", async () => {
  const before = await start();
  const root = (await says(before, WINDOW, "project: ")).match(/^project: "?([^"\n]+)/m)![1];
  const old = { panes: [{ tabs: ["docs/ball.md", "docs/gone.md"], on: "docs/ball.md" }, { tabs: ["docs/game-design.md"], on: "docs/game-design.md" }], focused: 1, ratio: 0.6, both: true, share: 0.3, folders: { "audio/": false }, loop: false, exportDir: null };
  const key = `tabs:${root}`;
  const app = await start({ ...large, storage: { [key]: JSON.stringify(old) } });
  await app.waitFor("role:tab[ball.md]");
  await app.waitFor("role:tablist[Tabs at the right]");
  expect(app.count("role:tab[gone.md]")).toBe(0);
  await app.waitUntil(() => !(key in app.storage()));
  await says(app, "projects/", "docs/ball.md", "front: 1", "audio: closed", "loop: false");
  await says(app, WINDOW, "split: 0.6", "show: both");
}, 60000);
