// Files that are gone, in the open window: it asks, and puts them back. Run with bin/test History, which gives the window and the
// strobe program a history of their own. src/try-door.tsx takes the files away and starts the program.
import { type App, expect, open, test } from "nsh/test";

const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);
let tries = 0;
/** Has src/try-door.tsx try something, and waits for what came of it. */
async function tried<T = Record<string, string>>(app: App, what: object): Promise<T> {
  const id = ++tries;
  await app.host.send("try", { id, ...what });
  await app.waitUntil(() => app.storage()[`tried-${id}`] !== undefined, { timeout: 20000 });
  const said = JSON.parse(app.storage()[`tried-${id}`]);
  if (said?.failed) throw new Error(said.failed);
  return said;
}
async function strobe(app: App, ...args: string[]) {
  const r = await tried<{ code: number; out: string; err: string }>(app, { run: args });
  if (r.code !== 0 || r.err) throw new Error(`${args.join(" ")}: ${r.err || r.out}`);
  return r.out;
}
const ASKS = /^(\d+) files of this project are gone\.$/;
const asks = (app: App) => app.texts().find((t) => ASKS.test(t));
/** A project of its own, beside the copy that all window tests share. */
async function start(name: string, size = { width: 1500, height: 920 }) {
  const app = await open("./src/try-door.tsx", size);
  await app.waitFor("role:tab[game-design.md]");
  const folder = `${(await tried(app, { read: "strobe.yaml" })).root}-${name}`;
  await strobe(app, "new", folder);
  for (let i = 0; i < 50 && !(await tried(app, { files: true }))["home/.local/state/strobe/open.yaml"]; i++) await app.wait(50);
  await strobe(app, "window", "project", folder);
  await strobe(app, "window", "open", "docs/art-style.md");
  // The first look keeps everything.
  await app.wait(2500);
  return { app, folder };
}
const read = async (app: App, path: string) => (await tried(app, { read: path })).text;

test("most files are gone, and come back", async () => {
  const { app, folder } = await start("many");
  const before = await read(app, "docs/art-style.md");
  await tried(app, { remove: ["docs", "scenes", ".agents", "fonts"], in: folder });
  await app.waitUntil(() => !!asks(app), { timeout: 10000 });
  expect(Number(ASKS.exec(asks(app)!)![1])).toBeGreaterThan(5);
  expect(app.count("role:button[Leave it]")).toBe(1);
  // The tab waits for the answer.
  await app.wait(2500);
  expect(app.count("role:tab[art-style.md]")).toBe(1);
  await shot(app, "history-gone");
  await app.press("role:button[Put them back]");
  await app.waitUntil(() => !asks(app), { timeout: 10000 });
  await app.wait(1500);
  expect(await read(app, "docs/art-style.md")).toBe(before);
  expect(app.count("role:tab[art-style.md]")).toBe(1);
  expect(asks(app)).toBe(undefined);
  await shot(app, "history-back");
  expect(await strobe(app, "history", "--project", folder)).toContain("put back");

  // The same again, and this time it is meant.
  await tried(app, { remove: ["docs", "scenes", ".agents", "fonts"], in: folder });
  await app.waitUntil(() => !!asks(app), { timeout: 10000 });
  await app.press("role:button[Leave it]");
  await app.wait(3500);
  expect(asks(app)).toBe(undefined);
  expect(app.count("role:tab[art-style.md]")).toBe(0);
}, 90000);

test("the whole folder is gone, and comes back with what was typed", async () => {
  const { app, folder } = await start("all", { width: 1000, height: 640 });
  const before = await read(app, "strobe.yaml");
  await tried(app, { remove: ["."], in: folder });
  await app.waitUntil(() => !!asks(app), { timeout: 10000 });
  // What is typed now waits: saving does not begin a new folder with one file in it.
  await app.type("label:Document text", "Typed meanwhile. ");
  await app.keyboard.press("mod+s");
  await app.wait(1500);
  expect(await strobe(app, "history", "lost")).toContain(folder);
  await shot(app, "history-folder");
  await app.press("role:button[Put them back]");
  await app.waitUntil(() => !asks(app), { timeout: 10000 });
  await app.wait(1500);
  expect(await read(app, "strobe.yaml")).toBe(before);
  await app.wait(1000);
  expect(await read(app, "docs/art-style.md")).toContain("Typed meanwhile.");
  expect(app.count("role:tab[art-style.md]")).toBe(1);
  expect(await strobe(app, "history", "lost")).not.toContain(folder);
}, 90000);
